use nokymac::lexer;
use nokymac::parser;
use nokymac::lower;
use nokymac::perceus;

fn main() {
    println!("--- Nokymac Compiler (Fase 1..3) ---");

    // Hemos añadido "basura", una variable que se calcula pero no se retorna ni se lee.
    let source_code = r#"
        fn process(unique data: Tensor) -> unique Tensor
        {
            let basura = data |> calculate_metrics
            let res = data |> normalize |> compute(42)
            return res
        }
    "#;

    // 1. Lexer & Parser (Frontend)
    let tokens = lexer::tokenize(source_code).unwrap();
    let mut parser = parser::Parser::new(tokens);
    let ast = parser.parse_program().unwrap();

    // 2. Lowering (AST -> IR)
    let mut lowerer = lower::LoweringContext::new();
    let mut ir_module = lowerer.lower_program(&ast);

    println!("\n[IR PRE-PERCEUS]");
    println!("{}", serde_json::to_string_pretty(&ir_module).unwrap());

    // 3. Algoritmo Perceus (Optimizador Lineal)
    perceus::PerceusPass::transform_module(&mut ir_module);

    println!("\n[IR POST-PERCEUS (Memoria resuelta)]");
    println!("{}", serde_json::to_string_pretty(&ir_module).unwrap());
}