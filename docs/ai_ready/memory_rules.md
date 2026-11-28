# Nokyma Memory Rules (Perceus Liveness)

1. **Liveness Analysis:** The compiler reads blocks bottom-up (backward flow).
2. **Drop:** If a declared variable is never read later in the block, the compiler injects a `Drop` immediately to free memory.
3. **Move:** The *last* read of a variable is translated to a destructive `Move`. The runtime steals the pointer instead of cloning.
4. **Dup:** Any read of a variable that is NOT the last read is handled via `Dup` (reference increment).
5. **Linear Qualifiers:** 
   - `unique`: Exclusive ownership. Consumable. Can cross fiber boundaries (`spawn`).
   - `borrow`: Temporary read-only access. CANNOT cross fiber boundaries.
