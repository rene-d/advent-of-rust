//! Massively parallel MD5 computations on the GPU.
//!
//! Two backends share the same API:
//!
//! - **Metal** on macOS. The shader is precompiled into a `.metallib` by
//!   `build.rs` when the Metal toolchain is installed. Otherwise, it is
//!   compiled at runtime by the Metal framework.
//! - **CUDA** elsewhere, with the `cuda` feature. The kernel is compiled at
//!   runtime by NVRTC, and the CUDA libraries are loaded dynamically: the
//!   CUDA toolkit is not needed to build, only the NVIDIA driver and NVRTC to
//!   run.
//!
//! On other platforms, or when no GPU is available, [`Md5Gpu::new`] returns
//! `None` and the caller falls back to the CPU.

/// Maximum message length (salt + decimal index): it must fit in a single
/// MD5 block.
const MAX_MESSAGE_LEN: usize = 55;

/// Maximum number of decimal digits of a `u32`.
const MAX_DIGITS: usize = 10;

/// Parameters passed to the kernels; must match `struct Params` in the shader.
#[repr(C)]
#[derive(Clone, Copy)]
struct Params {
    salt: [u32; 12],
    salt_len: u32,
    base: u32,
    arg: u32,
    max_results: u32,
}

impl Params {
    fn new(salt: &[u8], base: u32, arg: u32, max_results: u32) -> Self {
        assert!(
            salt.len() + MAX_DIGITS <= MAX_MESSAGE_LEN,
            "salt too long for a single MD5 block"
        );
        let mut words = [0u32; 12];
        for (i, &b) in salt.iter().enumerate() {
            words[i / 4] |= u32::from(b) << ((i % 4) * 8);
        }
        Self {
            salt: words,
            salt_len: u32::try_from(salt.len()).unwrap(),
            base,
            arg,
            max_results,
        }
    }
}

/// Convert the MD5 state returned by the GPU into a 16-byte digest.
#[must_use]
pub fn digest_bytes(state: [u32; 4]) -> [u8; 16] {
    let mut d = [0u8; 16];
    for (i, w) in state.iter().enumerate() {
        d[i * 4..i * 4 + 4].copy_from_slice(&w.to_le_bytes());
    }
    d
}

#[cfg(target_os = "macos")]
mod metal {
    use super::Params;
    use objc2::rc::Retained;
    use objc2::runtime::ProtocolObject;
    use objc2_foundation::NSString;
    use objc2_metal::{
        MTLBuffer, MTLCommandBuffer, MTLCommandEncoder, MTLCommandQueue, MTLComputeCommandEncoder,
        MTLComputePipelineState, MTLCreateSystemDefaultDevice, MTLDevice, MTLLibrary,
        MTLResourceOptions, MTLSize,
    };
    use std::ffi::c_void;
    use std::ptr::NonNull;

    #[cfg(md5gpu_metallib)]
    const METALLIB: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/md5.metallib"));

    #[cfg(not(md5gpu_metallib))]
    const SHADER: &str = include_str!("md5.metal");

    /// Load the precompiled library.
    #[cfg(md5gpu_metallib)]
    fn load_library(device: &Device) -> Option<Retained<ProtocolObject<dyn MTLLibrary>>> {
        let data = dispatch2::DispatchData::from_static_bytes(METALLIB);
        device
            .newLibraryWithData_error(&data)
            .map_err(|e| eprintln!("md5gpu: failed to load the metallib: {e}"))
            .ok()
    }

    /// Compile the shader from source.
    #[cfg(not(md5gpu_metallib))]
    fn load_library(device: &Device) -> Option<Retained<ProtocolObject<dyn MTLLibrary>>> {
        device
            .newLibraryWithSource_options_error(&NSString::from_str(SHADER), None)
            .map_err(|e| eprintln!("md5gpu: failed to compile the shader: {e}"))
            .ok()
    }

    /// Maximum number of search results per dispatch.
    const MAX_RESULTS: u32 = 1 << 16;

    type Device = ProtocolObject<dyn MTLDevice>;
    type Queue = ProtocolObject<dyn MTLCommandQueue>;
    type Pipeline = ProtocolObject<dyn MTLComputePipelineState>;
    type Buffer = ProtocolObject<dyn MTLBuffer>;

    /// Metal context: device, command queue and compiled kernels.
    pub struct Md5Gpu {
        device: Retained<Device>,
        queue: Retained<Queue>,
        search: Retained<Pipeline>,
        stretch: Retained<Pipeline>,
    }

    impl Md5Gpu {
        /// Initialize Metal and load the kernels. Returns `None` on failure.
        #[must_use]
        pub fn new() -> Option<Self> {
            let device = MTLCreateSystemDefaultDevice()?;
            let library = load_library(&device)?;

            let pipeline = |name: &str| {
                let function = library.newFunctionWithName(&NSString::from_str(name))?;
                device
                    .newComputePipelineStateWithFunction_error(&function)
                    .ok()
            };

            Some(Self {
                search: pipeline("md5_search")?,
                stretch: pipeline("md5_stretch")?,
                queue: device.newCommandQueue()?,
                device,
            })
        }

        fn buffer(&self, len: usize) -> Retained<Buffer> {
            self.device
                .newBufferWithLength_options(len.max(16), MTLResourceOptions::StorageModeShared)
                .expect("Metal buffer allocation")
        }

        /// Encode and run a kernel on `count` threads, then wait for completion.
        fn run(&self, pipeline: &Pipeline, params: &Params, buffers: &[&Buffer], count: u32) {
            let cmd = self.queue.commandBuffer().expect("command buffer");
            let enc = cmd.computeCommandEncoder().expect("compute encoder");
            enc.setComputePipelineState(pipeline);

            // SAFETY: `params` is a `#[repr(C)]` value that is valid during the call,
            // and the buffers outlive the execution (we wait for completion).
            unsafe {
                enc.setBytes_length_atIndex(
                    NonNull::from(params).cast::<c_void>(),
                    size_of::<Params>(),
                    0,
                );
                for (i, buf) in buffers.iter().enumerate() {
                    enc.setBuffer_offset_atIndex(Some(buf), 0, i + 1);
                }
            }

            let group = pipeline.maxTotalThreadsPerThreadgroup().min(256);
            enc.dispatchThreads_threadsPerThreadgroup(
                MTLSize {
                    width: count as usize,
                    height: 1,
                    depth: 1,
                },
                MTLSize {
                    width: group,
                    height: 1,
                    depth: 1,
                },
            );
            enc.endEncoding();
            cmd.commit();
            cmd.waitUntilCompleted();
        }

        /// Find, among the indices `start..start + count`, those whose first MD5
        /// word of "salt + index" satisfies `word & mask == 0`.
        ///
        /// Returns the (index, first word) pairs, sorted by index.
        ///
        /// # Panics
        /// If the salt is too long, or if there are more results than expected.
        #[must_use]
        pub fn search(&self, salt: &[u8], start: u32, count: u32, mask: u32) -> Vec<(u32, u32)> {
            let params = Params::new(salt, start, mask, MAX_RESULTS);
            let counter = self.buffer(4);
            let out = self.buffer(MAX_RESULTS as usize * 8);

            // SAFETY: shared buffer of at least 4 bytes, not used by the GPU at this point.
            unsafe { counter.contents().cast::<u32>().write(0) };

            self.run(&self.search, &params, &[&counter, &out], count);

            // SAFETY: the GPU is done; shared buffers are readable by the CPU.
            let found = unsafe { counter.contents().cast::<u32>().read() };
            assert!(
                found <= MAX_RESULTS,
                "too many results: reduce the batch size"
            );

            let results = unsafe {
                std::slice::from_raw_parts(
                    out.contents().cast::<(u32, u32)>().as_ptr(),
                    found as usize,
                )
            };
            let mut results = results.to_vec();
            results.sort_unstable_by_key(|r| r.0);
            results
        }

        /// For each index in `start..start + count`, compute the MD5 of
        /// "salt + index", then `rounds` times the MD5 of its hex representation.
        ///
        /// Returns the digests in index order.
        ///
        /// # Panics
        /// If the salt is too long.
        #[must_use]
        pub fn stretch(&self, salt: &[u8], start: u32, count: u32, rounds: u32) -> Vec<[u8; 16]> {
            let params = Params::new(salt, start, rounds, 0);
            let out = self.buffer(count as usize * 16);

            self.run(&self.stretch, &params, &[&out], count);

            // SAFETY: the GPU is done and has written `count` states of 4 words.
            let states = unsafe {
                std::slice::from_raw_parts(
                    out.contents().cast::<[u32; 4]>().as_ptr(),
                    count as usize,
                )
            };
            states.iter().map(|&s| super::digest_bytes(s)).collect()
        }
    }
}

#[cfg(target_os = "macos")]
pub use metal::Md5Gpu;

#[cfg(all(feature = "cuda", not(target_os = "macos")))]
mod cuda {
    use super::Params;
    use cudarc::driver::{
        CudaContext, CudaFunction, CudaStream, DeviceRepr, LaunchConfig, PushKernelArg,
    };
    use std::sync::Arc;

    const KERNEL: &str = include_str!("md5.cu");

    /// Maximum number of search results per launch.
    const MAX_RESULTS: u32 = 1 << 16;

    /// Number of threads per block.
    const BLOCK_SIZE: u32 = 256;

    // SAFETY: `Params` is `#[repr(C)]`, made only of `u32`, and mirrors
    // `struct Params` in the kernel: it can be passed by value.
    unsafe impl DeviceRepr for Params {}

    /// CUDA context: stream and compiled kernels.
    pub struct Md5Gpu {
        stream: Arc<CudaStream>,
        search: CudaFunction,
        stretch: CudaFunction,
    }

    impl Md5Gpu {
        /// Initialize CUDA and compile the kernels. Returns `None` on failure
        /// (no driver, no NVRTC, no device or compilation error).
        #[must_use]
        pub fn new() -> Option<Self> {
            // Check the libraries first: cudarc panics if they are missing.
            // SAFETY: these functions only try to load the shared libraries.
            let present = unsafe {
                cudarc::driver::sys::is_culib_present() && cudarc::nvrtc::sys::is_culib_present()
            };
            if !present {
                return None;
            }

            let ctx = CudaContext::new(0).ok()?;
            let ptx = cudarc::nvrtc::compile_ptx(KERNEL)
                .map_err(|e| eprintln!("md5gpu: failed to compile the kernel: {e}"))
                .ok()?;
            let module = ctx.load_module(ptx).ok()?;

            Some(Self {
                search: module.load_function("md5_search").ok()?,
                stretch: module.load_function("md5_stretch").ok()?,
                stream: ctx.default_stream(),
            })
        }

        const fn config(count: u32) -> LaunchConfig {
            LaunchConfig {
                grid_dim: (count.div_ceil(BLOCK_SIZE), 1, 1),
                block_dim: (BLOCK_SIZE, 1, 1),
                shared_mem_bytes: 0,
            }
        }

        /// Find, among the indices `start..start + count`, those whose first MD5
        /// word of "salt + index" satisfies `word & mask == 0`.
        ///
        /// Returns the (index, first word) pairs, sorted by index.
        ///
        /// # Panics
        /// If the salt is too long, if there are more results than expected,
        /// or on a CUDA error.
        #[must_use]
        pub fn search(&self, salt: &[u8], start: u32, count: u32, mask: u32) -> Vec<(u32, u32)> {
            if count == 0 {
                return Vec::new();
            }

            let params = Params::new(salt, start, mask, MAX_RESULTS);
            let mut found = self.stream.alloc_zeros::<u32>(1).expect("CUDA alloc");
            let mut out = self
                .stream
                .alloc_zeros::<u32>(MAX_RESULTS as usize * 2)
                .expect("CUDA alloc");

            let mut launch = self.stream.launch_builder(&self.search);
            launch
                .arg(&params)
                .arg(&count)
                .arg(&mut found)
                .arg(&mut out);
            // SAFETY: the arguments match the kernel signature, and the kernel
            // writes at most `MAX_RESULTS` pairs into `out`.
            unsafe { launch.launch(Self::config(count)) }.expect("CUDA launch");

            let found = self.stream.clone_dtoh(&found).expect("CUDA copy")[0];
            assert!(
                found <= MAX_RESULTS,
                "too many results: reduce the batch size"
            );

            let words = self
                .stream
                .clone_dtoh(&out.slice(..found as usize * 2))
                .expect("CUDA copy");
            let mut results: Vec<(u32, u32)> =
                words.as_chunks::<2>().0.iter().map(|&p| p.into()).collect();
            results.sort_unstable_by_key(|r| r.0);
            results
        }

        /// For each index in `start..start + count`, compute the MD5 of
        /// "salt + index", then `rounds` times the MD5 of its hex representation.
        ///
        /// Returns the digests in index order.
        ///
        /// # Panics
        /// If the salt is too long, or on a CUDA error.
        #[must_use]
        pub fn stretch(&self, salt: &[u8], start: u32, count: u32, rounds: u32) -> Vec<[u8; 16]> {
            if count == 0 {
                return Vec::new();
            }

            let params = Params::new(salt, start, rounds, 0);
            let mut out = self
                .stream
                .alloc_zeros::<u32>(count as usize * 4)
                .expect("CUDA alloc");

            let mut launch = self.stream.launch_builder(&self.stretch);
            launch.arg(&params).arg(&count).arg(&mut out);
            // SAFETY: the arguments match the kernel signature, and the kernel
            // writes exactly `count` states of 4 words into `out`.
            unsafe { launch.launch(Self::config(count)) }.expect("CUDA launch");

            let words = self.stream.clone_dtoh(&out).expect("CUDA copy");
            words
                .as_chunks::<4>()
                .0
                .iter()
                .map(|&s| super::digest_bytes(s))
                .collect()
        }
    }
}

#[cfg(all(feature = "cuda", not(target_os = "macos")))]
pub use cuda::Md5Gpu;

/// Stub for platforms without a GPU backend.
#[cfg(not(any(target_os = "macos", feature = "cuda")))]
pub struct Md5Gpu;

#[cfg(not(any(target_os = "macos", feature = "cuda")))]
impl Md5Gpu {
    #[must_use]
    pub const fn new() -> Option<Self> {
        None
    }

    #[must_use]
    pub fn search(&self, _: &[u8], _: u32, _: u32, _: u32) -> Vec<(u32, u32)> {
        unreachable!()
    }

    #[must_use]
    pub fn stretch(&self, _: &[u8], _: u32, _: u32, _: u32) -> Vec<[u8; 16]> {
        unreachable!()
    }
}

#[cfg(all(test, any(target_os = "macos", feature = "cuda")))]
mod tests {
    use super::*;

    fn hex(d: &[u8; 16]) -> String {
        format!("{:032x}", u128::from_be_bytes(*d))
    }

    #[test]
    fn stretch_matches_cpu() {
        let gpu = Md5Gpu::new().expect("GPU");
        let salt = b"abc";
        for rounds in [0, 1, 2016] {
            let got = gpu.stretch(salt, 9_990, 20, rounds);
            for (k, d) in got.iter().enumerate() {
                let mut h = md5::compute(format!("abc{}", 9_990 + k));
                for _ in 0..rounds {
                    h = md5::compute(format!("{h:x}"));
                }
                assert_eq!(
                    hex(d),
                    format!("{h:x}"),
                    "index {} rounds {rounds}",
                    9_990 + k
                );
            }
        }
    }

    #[test]
    fn search_matches_cpu() {
        let gpu = Md5Gpu::new().expect("GPU");
        // Sixteen zero bits: enough hits to compare, with indices of 1 to 7 digits.
        let mask = 0x0000_ffff;
        let got = gpu.search(b"abc", 0, 3_000_000, mask);
        let want: Vec<(u32, u32)> = (0..3_000_000u32)
            .filter_map(|i| {
                let d = md5::compute(format!("abc{i}")).0;
                let w = u32::from_le_bytes([d[0], d[1], d[2], d[3]]);
                (w & mask == 0).then_some((i, w))
            })
            .collect();
        assert!(want.len() > 10, "too few hits to compare");
        assert_eq!(got, want);
    }
}
