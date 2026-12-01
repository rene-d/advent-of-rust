#!/usr/bin/awk -f

{
    ids[$1 + 0]++
}

function before(a, b) {
    return ids[a] > ids[b] || (ids[a] == ids[b] && a + 0 < b + 0)
}

END {
    n = 0
    for (k in ids) {
        j = ++n
        while (j > 1 && before(k, r[j - 1])) {
            r[j] = r[j - 1]
            j--
        }
        r[j] = k
    }

    print r[1] * r[2] * r[3]
    print r[n] * r[n - 1] * r[n - 2]
}