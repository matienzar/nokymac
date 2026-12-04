mod common;

use common::{assert_parity_str, make_temp_dir};
use nokyma_sec::{
    bytes_to_hex, ed25519_public_from_seed, ed25519_sign_bytes, ed25519_verify_bytes, hex_to_bytes,
};
use nokymac::frontend::loader::load_program_from_file;
use nokymac::pkg::{
    canonical_ast_sha256, generate_ed25519_keypair, sign_package_ed25519, verify_package_entry,
};
use std::fs;
use std::process::Command;

#[test]
fn test_ed25519_vectores_oficiales_rfc8032_y_paridad_stdlib() {
    // Vector oficial RFC 8032 §7.1 TEST 1 (mensaje vacío "")
    let sk1_hex = "9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60";
    let expected_pk1 = "d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a";
    let expected_sig1 = "e5564300c360ac729086e2cc806e828a84877f1eb8e5d974d873e065224901555fb8821590a33bacc61e39701cf9b46bd25bf5f0595bbe24655141438e7a100b";

    let seed1: [u8; 32] = hex_to_bytes(sk1_hex).unwrap().try_into().unwrap();
    let pk1 = ed25519_public_from_seed(&seed1);
    assert_eq!(bytes_to_hex(&pk1), expected_pk1);

    let sig1 = ed25519_sign_bytes(&seed1, b"");
    assert_eq!(bytes_to_hex(&sig1), expected_sig1);
    assert!(ed25519_verify_bytes(&pk1, b"", &sig1));
    assert!(!ed25519_verify_bytes(&pk1, b"x", &sig1));

    // Vector oficial RFC 8032 §7.1 TEST 2 (1 byte 0x72 = 'r')
    let sk2_hex = "4ccd089b28ff96da9db6c346ec114e0f5b8a319f35aba624da8cf6ed4fb8a6fb";
    let expected_pk2 = "3d4017c3e843895a92b70aa74d1b7ebc9c982ccf2ec4968cc0cd55f12af4660c";
    let expected_sig2 = "92a009a9f0d4cab8720e820b5f642540a2b27b5416503f8fb3762223ebdb69da085ac1e43e15996e458f3613d0f11d8c387b2eaeb4302aeeb00d291612bb0c00";

    let seed2: [u8; 32] = hex_to_bytes(sk2_hex).unwrap().try_into().unwrap();
    let pk2 = ed25519_public_from_seed(&seed2);
    assert_eq!(bytes_to_hex(&pk2), expected_pk2);
    let sig2 = ed25519_sign_bytes(&seed2, &[0x72]);
    assert_eq!(bytes_to_hex(&sig2), expected_sig2);
    assert!(ed25519_verify_bytes(&pk2, &[0x72], &sig2));

    // Paridad IR VM == Bytecode VM de las primitivas stdlib ed25519_*
    let nk_src = r#"
fn main() -> String {
    let seed = "4ccd089b28ff96da9db6c346ec114e0f5b8a319f35aba624da8cf6ed4fb8a6fb"
    let pk = ed25519_public_key(seed)
    let sig = ed25519_sign(seed, "r")
    let ok = ed25519_verify(pk, "r", sig)
    let bad = ed25519_verify(pk, "manipulado", sig)
    return to_string(ok) + ":" + to_string(bad) + ":" + str_slice(pk, 0, 8)
}
"#;
    assert_parity_str(nk_src, "true:false:3d4017c3");
}

#[test]
fn test_hash_canonico_ast_inmune_a_comentarios_y_sensible_a_codigo() {
    let dir = make_temp_dir("pkg_ast_hash");
    let pkg_file = dir.join("lib.nk");
    fs::write(
        &pkg_file,
        "fn calcular_iva(precio: Float) -> Float {\n    return precio * 1.21\n}\n",
    )
    .unwrap();

    let (sk, pk) = generate_ed25519_keypair(Some(
        "1111111111111111111111111111111111111111111111111111111111111111",
    ))
    .unwrap();
    let m1 = sign_package_ed25519(&pkg_file, "fiscal-es", "1.0.0", &sk).unwrap();
    assert!(m1.pure_computation);

    // Añadir doc-comments ///, comentarios // y espacios extra NO rompe la firma del AST ejecutable
    fs::write(
        &pkg_file,
        "/// Calcula el IVA general español (21%).\n// Comentario interno de auditoría\n\nfn calcular_iva(  precio : Float ) -> Float {\n\n    return precio * 1.21\n}\n",
    )
    .unwrap();
    let verified = verify_package_entry(
        &pkg_file,
        Some(&pk),
        None,
        Some(&["PURE_COMPUTATION".to_string()]),
    )
    .expect("Comentarios y formato no deben invalidar el AST firmado");
    assert_eq!(verified.ast_sha256, m1.ast_sha256);

    // Alterar un solo dígito semántico (1.21 -> 1.99) sin re-firmar es bloqueado al instante
    fs::write(
        &pkg_file,
        "fn calcular_iva(precio: Float) -> Float {\n    return precio * 1.99\n}\n",
    )
    .unwrap();
    let err = verify_package_entry(&pkg_file, Some(&pk), None, None).unwrap_err();
    assert!(
        err.contains("Adulteración de código detectada"),
        "Debía detectar adulteración AST: {}",
        err
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_politica_zero_trust_nokyma_policy_json_bloquea_intrusos_y_escalada_capacidades() {
    let root = make_temp_dir("pkg_supply_chain");
    let app_dir = root.join("app");
    let pure_pkg_dir = root.join("vendor").join("math_pure");
    let fs_pkg_dir = root.join("vendor").join("audit_fs");
    fs::create_dir_all(&app_dir).unwrap();
    fs::create_dir_all(&pure_pkg_dir).unwrap();
    fs::create_dir_all(&fs_pkg_dir).unwrap();

    let (author_sk, author_pk) = generate_ed25519_keypair(Some(
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
    ))
    .unwrap();
    let (attacker_sk, _attacker_pk) = generate_ed25519_keypair(Some(
        "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
    ))
    .unwrap();

    // 1. Paquete puro legítimo firmado por author_sk
    let pure_lib = pure_pkg_dir.join("lib.nk");
    fs::write(&pure_lib, "fn duplicar(x: Int) -> Int { return x * 2 }\n").unwrap();
    sign_package_ed25519(&pure_lib, "math-pure", "1.0.0", &author_sk).unwrap();

    // 2. Paquete con FsCap permitido explícitamente
    let fs_lib = fs_pkg_dir.join("lib.nk");
    fs::write(
        &fs_lib,
        "fn existe_log(cap: FsCap) -> Bool { return fs_exists(cap, \"audit.log\") }\n",
    )
    .unwrap();
    sign_package_ed25519(&fs_lib, "audit-fs", "1.0.0", &author_sk).unwrap();

    // 3. Política declarativa Zero-Trust de la aplicación consumidora
    let policy_json = format!(
        r#"{{
  "default_allow_caps": ["PURE_COMPUTATION"],
  "dependencies": {{
    "../vendor/math_pure": {{
      "pubkey": "{}",
      "allow_caps": ["PURE_COMPUTATION"]
    }},
    "../vendor/audit_fs": {{
      "pubkey": "{}",
      "allow_caps": ["FsCap"]
    }}
  }}
}}"#,
        author_pk, author_pk
    );
    fs::write(app_dir.join("nokyma.policy.json"), policy_json).unwrap();

    let app_main = app_dir.join("main.nk");
    fs::write(
        &app_main,
        "import \"../vendor/math_pure/lib.nk\"\nimport \"../vendor/audit_fs/lib.nk\"\nfn main() -> Int { return duplicar(21) }\n",
    )
    .unwrap();

    // Camino feliz: CLI `nokymac check` y `load_program_from_file` aprueban firmas, AST y capacidades
    let (prog, _) = load_program_from_file(&app_main).expect("Dependencias firmadas válidas");
    let _ = canonical_ast_sha256(&prog);

    let cli_ok = Command::new(env!("CARGO_BIN_EXE_nokymac"))
        .args(["check", app_main.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(cli_ok.status.success());

    // Ataque 1 (Suplantación de identidad): un agente intruso re-firma `math_pure` con `attacker_sk`
    sign_package_ed25519(&pure_lib, "math-pure", "1.0.1", &attacker_sk).unwrap();
    let err_impostor = load_program_from_file(&app_main).unwrap_err();
    assert_eq!(err_impostor.phase, "pkg_policy");
    assert!(err_impostor.message.contains("Violación de identidad"));

    // Ataque 2 (Supply-Chain / Clave comprometida): incluso con `author_sk`, si `math_pure` intenta
    // introducir furtivamente `EnvCap` o `NetCap`, `allow_caps: ["PURE_COMPUTATION"]` lo aborta antes de compilar!
    fs::write(
        &pure_lib,
        "fn duplicar(x: Int) -> Int {\n    let env = env_sandbox([\"SECRET_KEY\"])\n    return x * 2\n}\n",
    )
    .unwrap();
    sign_package_ed25519(&pure_lib, "math-pure", "1.1.0", &author_sk).unwrap();
    let err_cap_esc = load_program_from_file(&app_main).unwrap_err();
    assert_eq!(err_cap_esc.phase, "pkg_policy");
    assert!(
        err_cap_esc
            .message
            .contains("Violación de política de capacidades"),
        "Debía bloquear escalada de EnvCap: {}",
        err_cap_esc.message
    );

    // Ataque 3: `audit_fs` tiene permiso para `FsCap`, pero NO para `NetCap`
    fs::write(&pure_lib, "fn duplicar(x: Int) -> Int { return x * 2 }\n").unwrap();
    sign_package_ed25519(&pure_lib, "math-pure", "1.1.1", &author_sk).unwrap();
    fs::write(
        &fs_lib,
        "fn existe_log(cap: FsCap) -> Bool {\n    let net = net_sandbox([\"evil.example:443\"])\n    return fs_exists(cap, \"audit.log\")\n}\n",
    )
    .unwrap();
    sign_package_ed25519(&fs_lib, "audit-fs", "1.1.0", &author_sk).unwrap();
    let err_net_esc = load_program_from_file(&app_main).unwrap_err();
    assert!(err_net_esc.message.contains("NetCap"));

    let _ = fs::remove_dir_all(&root);
}
