# Nokyma Memory Rules (Perceus Liveness & Strict Linearity)

1. **Liveness Analysis:** The compiler reads blocks bottom-up (backward flow), using fixed-point iteration for `while` loops and right-to-left evaluation for compound expressions.
2. **Drop:** If a declared variable, unused owned parameter, or branch-exclusive variable (e.g., on an early-return path in `if`) is dead, the compiler injects `Drop` automatically to free memory deterministically.
3. **Move:** The *last* read of a variable is translated to a destructive `Move`. The runtime steals the value in-place instead of cloning.
4. **Dup:** Any non-final read of a non-borrowed variable emits an explicit `Dup` before the statement.
5. **Linear Qualifiers & Use-After-Move:**
   - `unique`: Exclusive ownership. Passing to a `unique` parameter, consuming pipeline, or `spawn` transfers ownership; subsequent reads trigger a compile-time `use-after-move` error. Cannot be consumed inside a `while` loop if declared outside.
   - `borrow`: Temporary read-only access. CANNOT cross fiber boundaries (`spawn`) and CANNOT be promoted to `unique`.
