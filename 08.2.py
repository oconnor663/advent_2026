from math import sqrt, floor

def n_and_j(i, seed):
    assert(i >= len(seed))
    tail_i = i - len(seed)
    n = floor((-1 + sqrt(1 + 8 * tail_i)) / 2)
    j = tail_i - n * (n + 1) // 2
    return (n, j)

def source(i, seed):
    assert i >= len(seed)
    n, j = n_and_j(i, seed)
    backwards_j = n - j
    return n + backwards_j

def seed_source(i, seed):
    while i >= len(seed):
        i = source(i, seed)
    return i

seed = "scqtfwkp"
password = ""
for i in range(16):
    big_i = 1324 + 100000000000000 - 1 + i
    password += seed[seed_source(big_i, seed)]
print(password)
