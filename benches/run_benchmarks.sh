#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT

echo "=== Compilando nokymac (release) y binarios comparativos (C11, Rust, Go, Python 3.12) ==="
cargo build --release --manifest-path "$ROOT_DIR/Cargo.toml" --quiet
NOKYMAC="$ROOT_DIR/target/release/nokymac"

"$NOKYMAC" build --native -o "$TMP_DIR/nk_fib" "$ROOT_DIR/demo/aot_benchmarks/fib_collatz.nk" >/dev/null
"$NOKYMAC" build --native -o "$TMP_DIR/nk_mat" "$ROOT_DIR/demo/aot_benchmarks/matmul_simd.nk" >/dev/null

cat > "$TMP_DIR/c_fib.c" << 'EOF'
#include <stdint.h>
#include <stdio.h>
static int64_t fib(int64_t n) { return n <= 1 ? n : fib(n - 1) + fib(n - 2); }
static int64_t collatz(int64_t lim) {
    int64_t total = 0;
    for (int64_t i = 1; i <= lim; i++) {
        int64_t n = i;
        while (n > 1) { n = (n % 2 == 0) ? (n / 2) : (n * 3 + 1); total++; }
    }
    return total;
}
int main(void) { printf("%lld\n", (long long)(fib(36) + collatz(100000))); return 0; }
EOF
gcc -std=c11 -O3 -march=native "$TMP_DIR/c_fib.c" -o "$TMP_DIR/c_fib"

cat > "$TMP_DIR/rs_fib.rs" << 'EOF'
fn fib(n: i64) -> i64 { if n <= 1 { n } else { fib(n - 1) + fib(n - 2) } }
fn collatz(lim: i64) -> i64 {
    let mut total = 0i64;
    for i in 1..=lim {
        let mut n = i;
        while n > 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; total += 1; }
    }
    total
}
fn main() { println!("{}", fib(36) + collatz(100000)); }
EOF
rustc -C opt-level=3 -C target-cpu=native "$TMP_DIR/rs_fib.rs" -o "$TMP_DIR/rs_fib"

cat > "$TMP_DIR/go_fib.go" << 'EOF'
package main
import "fmt"
func fib(n int64) int64 {
    if n <= 1 { return n }
    return fib(n-1) + fib(n-2)
}
func collatz(lim int64) int64 {
    var total int64 = 0
    for i := int64(1); i <= lim; i++ {
        n := i
        for n > 1 {
            if n%2 == 0 { n /= 2 } else { n = n*3 + 1 }
            total++
        }
    }
    return total
}
func main() { fmt.Println(fib(36) + collatz(100000)) }
EOF
go build -o "$TMP_DIR/go_fib" "$TMP_DIR/go_fib.go"

cat > "$TMP_DIR/py_fib.py" << 'EOF'
def fib(n):
    return n if n <= 1 else fib(n - 1) + fib(n - 2)
def collatz(lim):
    total = 0
    for i in range(1, lim + 1):
        n = i
        while n > 1:
            n = n // 2 if n % 2 == 0 else n * 3 + 1
            total += 1
    return total
print(fib(36) + collatz(100000))
EOF

cat > "$TMP_DIR/c_mat.c" << 'EOF'
#include <stdlib.h>
#include <stdio.h>
int main(void) {
    const int N = 256;
    double* restrict A = malloc(N * N * sizeof(double));
    double* restrict B = malloc(N * N * sizeof(double));
    double* restrict C = malloc(N * N * sizeof(double));
    for (int i = 0; i < N * N; i++) { A[i] = 2.5; B[i] = 0.8; }
    double acc = 0.0;
    for (int it = 0; it < 10; it++) {
        for (int i = 0; i < N * N; i++) C[i] = 0.0;
        for (int i = 0; i < N; i++) {
            for (int k = 0; k < N; k++) {
                double aik = A[i * N + k];
                for (int j = 0; j < N; j++) C[i * N + j] += aik * B[k * N + j];
            }
        }
        for (int i = 0; i < N * N; i++) acc += C[i];
    }
    printf("%.0f\n", acc);
    free(A); free(B); free(C);
    return 0;
}
EOF
gcc -std=c11 -O3 -march=native "$TMP_DIR/c_mat.c" -o "$TMP_DIR/c_mat"

cat > "$TMP_DIR/py_mat.py" << 'EOF'
N = 256
A = [2.5] * (N * N)
B = [0.8] * (N * N)
C = [0.0] * (N * N)
for i in range(N):
    iN = i * N
    for k in range(N):
        aik = A[iN + k]
        kN = k * N
        for j in range(N):
            C[iN + j] += aik * B[kN + j]
print(int(sum(C) * 10))
EOF

python3 - "$TMP_DIR" "$NOKYMAC" "$ROOT_DIR" << 'PY'
import subprocess, sys, time

tmp, nokymac, root = sys.argv[1], sys.argv[2], sys.argv[3]

def measure(label, cmd, scale=1.0):
    t0 = time.perf_counter()
    out = subprocess.check_output(cmd, text=True).strip().splitlines()[-1]
    dt_ms = (time.perf_counter() - t0) * 1000.0 * scale
    print(f"{label:42s} | {dt_ms:9.2f} ms | salida: {out}")

print("\n--- Benchmark 1: fib(36) + Collatz(100k) ---")
measure("Nokyma Native AOT (-O3 + contratos)", [f"{tmp}/nk_fib"])
measure("C11 (gcc -O3 -march=native)", [f"{tmp}/c_fib"])
measure("Rust (rustc -O3)", [f"{tmp}/rs_fib"])
measure("Go 1.24 (go build)", [f"{tmp}/go_fib"])
measure("Python 3.12 (CPython)", ["python3", f"{tmp}/py_fib.py"])

print("\n--- Benchmark 2: 10x MatMul 256x256 (f64) ---")
measure("Nokyma Native AOT (-O3 SIMD + Perceus)", [f"{tmp}/nk_mat"])
measure("C11 (gcc -O3 -march=native)", [f"{tmp}/c_mat"])
measure("Nokyma Bytecode VM (nokyma-tensor SIMD)", [nokymac, "run", f"{root}/demo/aot_benchmarks/matmul_simd.nk"])
measure("Python 3.12 (10x extrapolado desde 1 iter)", ["python3", f"{tmp}/py_mat.py"], scale=10.0)
PY
