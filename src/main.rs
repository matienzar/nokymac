use nokymac::lexer;
use nokymac::lower;
use nokymac::parser;
use nokymac::perceus;
// No hace falta importar typecheck explícitamente si usamos nokymac::typecheck::TypeChecker

fn main() {
    println!("--- Nokymac Compiler (Pipeline Completo: AST -> TypeCheck -> IR -> Perceus) ---");

    // CÓDIGO DE PRUEBA: Violación de concurrencia Share-Nothing.
    // El TypeChecker debe abortar la compilación porque intentamos hacer un 'spawn'
    // pasándole un préstamo de memoria (borrow) en lugar de una propiedad exclusiva (unique).
    // PRUEBA: Cambia 'borrow data: Tensor' por 'unique data: Tensor' para que compile en verde.
    let source_code = r#"
        fn process(borrow data: Tensor) -> unique Tensor
        {
            // Lanzamos una fibra/hilo pasándole la variable
            spawn data |> calculate_metrics
            
            let res = data |> normalize |> compute(42)
            return res
        }
    "#;

    // 1. Lexer & Parser (Frontend)
    let tokens = lexer::tokenize(source_code).unwrap();
    let mut parser = parser::Parser::new(tokens);
    let ast = parser.parse_program().unwrap();

    // 2. Type Checker (El Guardián: Tipos y Concurrencia)
    println!("\n[1] Analizando tipos y reglas de concurrencia...");
    let mut checker = nokymac::typecheck::TypeChecker::new();
    match checker.check_program(&ast) {
        Ok(_) => println!("✅ Type Checker superado. Todo legal."),
        Err(e) => {
            eprintln!("❌ Error de Tipos: {} (cerca del byte {:?})", e.message, e.span);
            // Abortamos la compilación. No se puede generar IR de código ilegal.
            return; 
        }
    }

    // 3. Lowering (AST -> IR)
    let mut lowerer = lower::LoweringContext::new();
    let mut ir_module = lowerer.lower_program(&ast);

    println!("\n[2] IR PRE-PERCEUS");
    println!("{}", serde_json::to_string_pretty(&ir_module).unwrap());

    // 4. Algoritmo Perceus (Optimizador Lineal / Memoria sin GC)
    perceus::PerceusPass::transform_module(&mut ir_module);

    println!("\n[3] IR POST-PERCEUS (Memoria estática resuelta)");
    println!("{}", serde_json::to_string_pretty(&ir_module).unwrap());
}