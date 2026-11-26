// MD5 kernels for CUDA, compiled at runtime by NVRTC.
//
// Port of md5.metal: every message fits in a single 64-byte block (at most
// 55 bytes of data), which is enough for the "salt + decimal index" puzzles.

typedef unsigned int uint;

#define F(x, y, z) ((z) ^ ((x) & ((y) ^ (z))))
#define G(x, y, z) ((y) ^ ((z) & ((x) ^ (y))))
#define H(x, y, z) ((x) ^ (y) ^ (z))
#define I(x, y, z) ((y) ^ ((x) | ~(z)))

#define STEP(f, a, b, c, d, x, t, s) \
    (a) += f((b), (c), (d)) + (x) + (t); \
    (a) = __funnelshift_l((a), (a), (s)); \
    (a) += (b);

// Compute the MD5 of an already padded block; write the state (A, B, C, D).
__device__ __forceinline__ void md5_block(const uint *M, uint h[4])
{
    uint a = 0x67452301, b = 0xefcdab89, c = 0x98badcfe, d = 0x10325476;

    STEP(F, a, b, c, d, M[0], 0xd76aa478, 7)
    STEP(F, d, a, b, c, M[1], 0xe8c7b756, 12)
    STEP(F, c, d, a, b, M[2], 0x242070db, 17)
    STEP(F, b, c, d, a, M[3], 0xc1bdceee, 22)
    STEP(F, a, b, c, d, M[4], 0xf57c0faf, 7)
    STEP(F, d, a, b, c, M[5], 0x4787c62a, 12)
    STEP(F, c, d, a, b, M[6], 0xa8304613, 17)
    STEP(F, b, c, d, a, M[7], 0xfd469501, 22)
    STEP(F, a, b, c, d, M[8], 0x698098d8, 7)
    STEP(F, d, a, b, c, M[9], 0x8b44f7af, 12)
    STEP(F, c, d, a, b, M[10], 0xffff5bb1, 17)
    STEP(F, b, c, d, a, M[11], 0x895cd7be, 22)
    STEP(F, a, b, c, d, M[12], 0x6b901122, 7)
    STEP(F, d, a, b, c, M[13], 0xfd987193, 12)
    STEP(F, c, d, a, b, M[14], 0xa679438e, 17)
    STEP(F, b, c, d, a, M[15], 0x49b40821, 22)

    STEP(G, a, b, c, d, M[1], 0xf61e2562, 5)
    STEP(G, d, a, b, c, M[6], 0xc040b340, 9)
    STEP(G, c, d, a, b, M[11], 0x265e5a51, 14)
    STEP(G, b, c, d, a, M[0], 0xe9b6c7aa, 20)
    STEP(G, a, b, c, d, M[5], 0xd62f105d, 5)
    STEP(G, d, a, b, c, M[10], 0x02441453, 9)
    STEP(G, c, d, a, b, M[15], 0xd8a1e681, 14)
    STEP(G, b, c, d, a, M[4], 0xe7d3fbc8, 20)
    STEP(G, a, b, c, d, M[9], 0x21e1cde6, 5)
    STEP(G, d, a, b, c, M[14], 0xc33707d6, 9)
    STEP(G, c, d, a, b, M[3], 0xf4d50d87, 14)
    STEP(G, b, c, d, a, M[8], 0x455a14ed, 20)
    STEP(G, a, b, c, d, M[13], 0xa9e3e905, 5)
    STEP(G, d, a, b, c, M[2], 0xfcefa3f8, 9)
    STEP(G, c, d, a, b, M[7], 0x676f02d9, 14)
    STEP(G, b, c, d, a, M[12], 0x8d2a4c8a, 20)

    STEP(H, a, b, c, d, M[5], 0xfffa3942, 4)
    STEP(H, d, a, b, c, M[8], 0x8771f681, 11)
    STEP(H, c, d, a, b, M[11], 0x6d9d6122, 16)
    STEP(H, b, c, d, a, M[14], 0xfde5380c, 23)
    STEP(H, a, b, c, d, M[1], 0xa4beea44, 4)
    STEP(H, d, a, b, c, M[4], 0x4bdecfa9, 11)
    STEP(H, c, d, a, b, M[7], 0xf6bb4b60, 16)
    STEP(H, b, c, d, a, M[10], 0xbebfbc70, 23)
    STEP(H, a, b, c, d, M[13], 0x289b7ec6, 4)
    STEP(H, d, a, b, c, M[0], 0xeaa127fa, 11)
    STEP(H, c, d, a, b, M[3], 0xd4ef3085, 16)
    STEP(H, b, c, d, a, M[6], 0x04881d05, 23)
    STEP(H, a, b, c, d, M[9], 0xd9d4d039, 4)
    STEP(H, d, a, b, c, M[12], 0xe6db99e5, 11)
    STEP(H, c, d, a, b, M[15], 0x1fa27cf8, 16)
    STEP(H, b, c, d, a, M[2], 0xc4ac5665, 23)

    STEP(I, a, b, c, d, M[0], 0xf4292244, 6)
    STEP(I, d, a, b, c, M[7], 0x432aff97, 10)
    STEP(I, c, d, a, b, M[14], 0xab9423a7, 15)
    STEP(I, b, c, d, a, M[5], 0xfc93a039, 21)
    STEP(I, a, b, c, d, M[12], 0x655b59c3, 6)
    STEP(I, d, a, b, c, M[3], 0x8f0ccc92, 10)
    STEP(I, c, d, a, b, M[10], 0xffeff47d, 15)
    STEP(I, b, c, d, a, M[1], 0x85845dd1, 21)
    STEP(I, a, b, c, d, M[8], 0x6fa87e4f, 6)
    STEP(I, d, a, b, c, M[15], 0xfe2ce6e0, 10)
    STEP(I, c, d, a, b, M[6], 0xa3014314, 15)
    STEP(I, b, c, d, a, M[13], 0x4e0811a1, 21)
    STEP(I, a, b, c, d, M[4], 0xf7537e82, 6)
    STEP(I, d, a, b, c, M[11], 0xbd3af235, 10)
    STEP(I, c, d, a, b, M[2], 0x2ad7d2bb, 15)
    STEP(I, b, c, d, a, M[9], 0xeb86d391, 21)

    h[0] = a + 0x67452301;
    h[1] = b + 0xefcdab89;
    h[2] = c + 0x98badcfe;
    h[3] = d + 0x10325476;
}

// Shared parameters: the salt, already packed into little-endian words and
// zero-padded. Must match `struct Params` in lib.rs.
struct Params {
    uint salt[12];
    uint salt_len;
    uint base;
    uint arg;          // mask (search) or number of rounds (stretch)
    uint max_results;
};

__device__ __forceinline__ void put_byte(uint *M, uint pos, uint c)
{
    M[pos >> 2] |= c << ((pos & 3) * 8);
}

// Build the padded block for "salt + decimal representation of index".
__device__ __forceinline__ void build_message(const Params &p, uint index, uint *M)
{
    for (uint i = 0; i < 12; i++) M[i] = p.salt[i];
    for (uint i = 12; i < 16; i++) M[i] = 0;

    uint n = 1;
    for (uint t = index; t >= 10; t /= 10) n++;

    uint len = p.salt_len + n;
    uint pos = len;
    uint t = index;
    for (uint i = 0; i < n; i++) {
        pos--;
        put_byte(M, pos, '0' + t % 10);
        t /= 10;
    }

    put_byte(M, len, 0x80);
    M[14] = len * 8;
}

// Convert 4 nibbles (two bytes) into 4 lowercase hex characters.
__device__ __forceinline__ uint hex_word(uint bytes2)
{
    uint w = 0;
    for (uint k = 0; k < 2; k++) {
        uint b = (bytes2 >> (k * 8)) & 0xff;
        uint hi = b >> 4, lo = b & 15;
        uint chi = hi + (hi < 10 ? '0' : 'a' - 10);
        uint clo = lo + (lo < 10 ? '0' : 'a' - 10);
        w |= (chi | (clo << 8)) << (k * 16);
    }
    return w;
}

// Search: report the indices whose first hash word, masked with `arg`, is
// zero. Results are (index, word) pairs written in no particular order.
extern "C" __global__ void md5_search(Params p, uint count, uint *found, uint *out)
{
    uint gid = blockIdx.x * blockDim.x + threadIdx.x;
    if (gid >= count) return;

    uint index = p.base + gid;
    uint M[16], h[4];
    build_message(p, index, M);
    md5_block(M, h);

    if ((h[0] & p.arg) == 0) {
        uint slot = atomicAdd(found, 1u);
        if (slot < p.max_results) {
            out[2 * slot] = index;
            out[2 * slot + 1] = h[0];
        }
    }
}

// Key stretching: MD5 of "salt + index", then `arg` times the MD5 of the
// hex representation of the previous hash.
extern "C" __global__ void md5_stretch(Params p, uint count, uint *out)
{
    uint gid = blockIdx.x * blockDim.x + threadIdx.x;
    if (gid >= count) return;

    uint M[16], h[4];
    build_message(p, p.base + gid, M);
    md5_block(M, h);

    for (uint r = 0; r < p.arg; r++) {
        for (uint i = 0; i < 4; i++) {
            M[2 * i] = hex_word(h[i] & 0xffff);
            M[2 * i + 1] = hex_word(h[i] >> 16);
        }
        M[8] = 0x80;
        for (uint i = 9; i < 16; i++) M[i] = 0;
        M[14] = 32 * 8;
        md5_block(M, h);
    }

    for (uint i = 0; i < 4; i++) out[4 * gid + i] = h[i];
}
