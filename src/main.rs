use nokymac::lexer;
use nokymac::parser;

fn main() {
    println!("--- Nokymac Compiler (Fase 1: Frontend) ---");

    // Código fuente de prueba escrito en Nokyma
    let source_code = r#"
        type Port = Int where self >= 0 and self <= 65535

        fn process(unique data: Tensor) -> unique Tensor
            requires data.length > 0
            ensures result.length == data.length
        {
            let res = data |> normalize |> compute(42)
            return res
        }
    "#;

    println!("\n[1] Tokenizando...");
    let tokens = match lexer::tokenize(source_code) {
        Ok(t) => {
            println!("✅ Lexer finalizado: {} tokens extraídos.", t.len());
            t
        }
        Err((msg, span)) => {
            eprintln!("❌ Error léxico: {} en el byte {:?}", msg, span);
            return;
        }
    };

    println!("\n[2] Parseando AST...");
    let mut parser = parser::Parser::new(tokens);
    match parser.parse_program() {
        Ok(ast) => {
            println!("✅ AST generado exitosamente.");
            
            // Usamos serde_json para convertir el AST a formato legible para IA
            let json_ast = serde_json::to_string_pretty(&ast).unwrap();
            println!("\n[3] Árbol Sintáctico Abstracto (JSON):\n");
            println!("{}", json_ast);
            
            // FASE 2: LOWERING A NOKYMA IR
            println!("\n[4] Transformando a Nokyma IR...");
            let mut lowerer = nokymac::lower::LoweringContext::new();
            let ir_module = lowerer.lower_program(&ast);
            
            let json_ir = serde_json::to_string_pretty(&ir_module).unwrap();
            println!("\n[5] Representación Intermedia (IR Aplanado):\n");
            println!("{}", json_ir);
        }
        Err(e) => {
            eprintln!("❌ Error de parseo: {} en el byte {:?}", e.message, e.span);
        }
    }
}
