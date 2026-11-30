mod common;

use common::{assert_compile_err, assert_parity_int, assert_parity_str, assert_runtime_err};

#[test]
fn test_interface_multiples_implementaciones_dot_path_y_pipeline() {
    let source = r##"
        interface Formateador {
            fn formatear(borrow self: Self, etiqueta: String) -> String
                requires etiqueta.length > 0
                ensures result.length > 0
            fn peso(borrow self: Self) -> Int
        }

        struct NodoSimple {
            id: Int
        }

        struct NodoPrefijo {
            prefijo: String,
            nivel: Int
        }

        impl Formateador for NodoSimple {
            fn formatear(borrow self: Self, etiqueta: String) -> String {
                return etiqueta + "#" + to_string(self.id)
            }
            fn peso(borrow self: Self) -> Int {
                return self.id * 10
            }
        }

        impl Formateador for NodoPrefijo {
            fn formatear(borrow n: NodoPrefijo, etiqueta: String) -> String {
                return "[" + n.prefijo + "] " + etiqueta
            }
            fn peso(borrow n: NodoPrefijo) -> Int {
                return n.nivel * 5
            }
        }

        fn main() -> String {
            let a = NodoSimple { id: 3 }
            let b = NodoPrefijo { prefijo: "CORE", nivel: 4 }

            // 1. Llamada con punto (.metodo)
            let s1 = a.formatear("item")
            // 2. Llamada asociada explícita (Tipo::metodo)
            let s2 = NodoPrefijo::formatear(b, "ok")
            // 3. Llamada en pipeline (|> Tipo::metodo)
            let total = (a |> NodoSimple::peso) + b.peso()

            return s1 + "|" + s2 + "|" + to_string(total)
        }
    "##;

    assert_parity_str(source, "item#3|[CORE] ok|50");
}

#[test]
fn test_interface_hereda_contratos_requires_y_ensures_liskov() {
    // Aunque `impl` cambie el nombre del parámetro (`clave` -> `k`) y no repita `requires`/`ensures`,
    // los contratos definidos en `interface` se heredan y ejecutan obligatoriamente.
    let fail_requires = r#"
        interface Validador {
            fn validar(borrow self: Self, clave: String) -> Int
                requires clave.length >= 3
                ensures result > 0
        }

        struct ValidadorBasico { base: Int }

        impl Validador for ValidadorBasico {
            fn validar(borrow v: ValidadorBasico, k: String) -> Int {
                return v.base + k.length
            }
        }

        fn main() -> Int {
            let v = ValidadorBasico { base: 10 }
            return v.validar("ab")
        }
    "#;
    assert_runtime_err(fail_requires, "VIOLACIÓN DE CONTRATO");

    let fail_ensures = r#"
        interface Validador {
            fn validar(borrow self: Self, clave: String) -> Int
                requires clave.length >= 3
                ensures result > 0
        }

        struct ValidadorRoto { base: Int }

        impl Validador for ValidadorRoto {
            fn validar(borrow v: ValidadorRoto, k: String) -> Int {
                return 0
            }
        }

        fn main() -> Int {
            let v = ValidadorRoto { base: 1 }
            return v.validar("abc")
        }
    "#;
    assert_runtime_err(fail_ensures, "VIOLACIÓN DE CONTRATO");
}

#[test]
fn test_interface_linealidad_unique_self_y_metodos_inherentes() {
    let ok_linear = r#"
        struct Sesion { pasos: Int }

        impl Sesion {
            fn nueva(inicial: Int) -> unique Sesion {
                return Sesion { pasos: inicial }
            }
            fn avanzar(unique self: Self, delta: Int) -> unique Sesion {
                return Sesion { pasos: self.pasos + delta }
            }
            fn cerrar(unique self: Self) -> Int {
                return self.pasos
            }
        }

        fn main() -> Int {
            let s1: unique Sesion = Sesion::nueva(10)
            let s2: unique Sesion = s1.avanzar(15)
            return s2.cerrar()
        }
    "#;
    let stats = assert_parity_int(ok_linear, 25);
    assert!(stats.moves >= 2);

    // Usar `s1` después de consumirlo en `.avanzar(...)` debe fallar en compilación (use-after-move)
    let bad_reuse = r#"
        struct Sesion { pasos: Int }

        impl Sesion {
            fn cerrar(unique self: Self) -> Int {
                return self.pasos
            }
        }

        fn main() -> Int {
            let s1: unique Sesion = Sesion { pasos: 5 }
            let a = s1.cerrar()
            let b = s1.cerrar()
            return a + b
        }
    "#;
    assert_compile_err(bad_reuse, "use-after-move");
}

#[test]
fn test_interface_validaciones_estaticas_faltantes_tipos_y_calificadores() {
    // 1. Falta método obligatorio de la interfaz
    let missing_method = r#"
        interface Servicio {
            fn iniciar(borrow self: Self) -> Bool
            fn detener(borrow self: Self) -> Bool
        }
        struct MiServicio { activo: Bool }
        impl Servicio for MiServicio {
            fn iniciar(borrow self: Self) -> Bool { return true }
        }
        fn main() -> Int { return 0 }
    "#;
    assert_compile_err(missing_method, "Falta implementar el método 'detener'");

    // 2. Calificador lineal distinto (`borrow` en interfaz vs `unique` en impl)
    let bad_qualifier = r#"
        interface Lector {
            fn leer(borrow self: Self) -> Int
        }
        struct Archivo { tam: Int }
        impl Lector for Archivo {
            fn leer(unique self: Self) -> Int { return self.tam }
        }
        fn main() -> Int { return 0 }
    "#;
    assert_compile_err(bad_qualifier, "Tipo o calificador lineal incompatible");

    // 3. Método ajeno a la interfaz
    let extra_method = r#"
        interface Ping {
            fn ping(borrow self: Self) -> Int
        }
        struct Host { id: Int }
        impl Ping for Host {
            fn ping(borrow self: Self) -> Int { return self.id }
            fn secreto(borrow self: Self) -> Int { return 99 }
        }
        fn main() -> Int { return 0 }
    "#;
    assert_compile_err(extra_method, "no pertenece a la interfaz");

    // 4. Llamada a función inexistente es rechazada estáticamente
    let unknown_fn = r#"
        fn main() -> Int {
            return funcion_fantasma(1)
        }
    "#;
    assert_compile_err(unknown_fn, "Función no declarada");
}
