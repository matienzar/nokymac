use nokymac::{lexer, lower, parser, perceus, typecheck, vm};

/// Helper que lanza el pipeline completo de Nokyma para los tests
fn run_nokyma(source: &str, input_tensor: i64) -> Result<vm::Value, String> {
    // 1. Lexer & Parser
    let tokens = lexer::tokenize(source).map_err(|(msg, _)| msg)?;
    let mut parser = parser::Parser::new(tokens);
    let ast = parser.parse_program().map_err(|e| e.message)?;

    // 2. Type Checker
    let mut checker = typecheck::TypeChecker::new();
    checker.check_program(&ast).map_err(|e| e.message)?;

    // 3. Lowering
    let mut lowerer = lower::LoweringContext::new();
    let mut ir_module = lowerer.lower_program(&ast);

    // 4. Perceus Memory Pass
    perceus::PerceusPass::transform_module(&mut ir_module);

    // 5. Virtual Machine Execution
    let mut runtime = vm::VirtualMachine::new();
    let main_func = ir_module
        .functions
        .iter()
        .find(|f| f.name == "process")
        .ok_or("No se encontró la función 'process'")?;

    runtime.execute_function(main_func, vec![vm::Value::Tensor(input_tensor)])
}

#[test]
fn test_camino_feliz_ejecucion_matematica() {
    let code = r#"
        fn process(unique data: Tensor) -> unique Tensor
            requires data.length > 0
        {
            let res = data |> normalize |> compute(42)
            return res
        }
    "#;

    // Ejecutamos con un Tensor válido (100)
    let result = run_nokyma(code, 100).expect("El pipeline falló en un caso válido");
    
    // Verificamos que la VM calculó matemáticamente (100 + 10) * 42 = 4620
    if let vm::Value::Tensor(val) = result {
        assert_eq!(val, 4620, "El cálculo del pipeline en la VM es incorrecto");
    } else {
        panic!("El tipo de retorno no es un Tensor");
    }
}

#[test]
fn test_error_concurrencia_share_nothing() {
    let code = r#"
        fn process(borrow data: Tensor) -> unique Tensor {
            // Intentar lanzar un hilo con memoria prestada debe romper la compilación
            spawn data |> calculate_metrics
            return data
        }
    "#;

    let err = run_nokyma(code, 100).expect_err("Debería haber fallado el Type Checker");
    assert!(
        err.contains("Concurrencia Share-Nothing violada"),
        "El TypeChecker no bloqueó el acceso concurrente inseguro"
    );
}

#[test]
fn test_error_contrato_design_by_contract() {
    let code = r#"
        fn process(unique data: Tensor) -> unique Tensor
            requires data.length > 0
        {
            return data
        }
    "#;

    // Ejecutamos con un Tensor inválido (0)
    let err = run_nokyma(code, 0).expect_err("Debería haber fallado en la VM");
    assert!(
        err.contains("VIOLACIÓN DE CONTRATO"),
        "La VM no abortó la ejecución al violar la precondición"
    );
}

#[test]
fn test_memoria_perceus_reutilizacion_y_move() {
    // Aquí obligamos al compilador a lidiar con 'data' dos veces.
    // Además, guardamos el primer resultado en 'a' pero nunca lo usamos.
    let code = r#"
        fn process(unique data: Tensor) -> unique Tensor
            requires data.length > 0
        {
            let a = data |> calculate_metrics
            let b = data |> normalize |> compute(42)
            return b
        }
    "#;

    // Ejecutamos con un Tensor válido (100)
    let result = run_nokyma(code, 100).expect("El pipeline falló en la ejecución del test Dup");
    
    // El cálculo del pipeline b = normalize(data) |> compute(42) 
    // => (100 + 10) * 42 = 4620
    if let vm::Value::Tensor(val) = result {
        assert_eq!(val, 4620, "El valor final tras reutilizar memoria no es correcto");
    } else {
        panic!("El tipo de retorno no es un Tensor");
    }
}