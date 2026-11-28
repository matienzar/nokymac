# Nokyma Quickstart

Here is how you write and execute your first Nokyma script.

## 1. Hello World Pipeline

Create `hello.nk`:
```nokyma
fn main(unique data: Tensor) -> unique Tensor
    requires data.length > 0
{
    let metrics = data |> calculate_metrics
    let result = data |> normalize |> compute(42)
    return result
}
```

## 2. Compiling and Validating
Run the static analysis (Type Checker + Perceus Memory + Contracts):
`cargo run -- check hello.nk`

## 3. Execution
Run the script on the Nokyma VM:
`cargo run -- run hello.nk`

The compiler automatically handles memory drops, in-place destructive moves, and contract validation.
