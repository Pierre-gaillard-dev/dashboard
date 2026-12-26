//! Prépare ce qui est embarqué dans le binaire :
//!
//! 1. les tokens de `docs/design-tokens.json`, convertis en variables CSS ;
//! 2. `style.css` : ces tokens, puis `data/style/`, puis la CSS de chaque widget ;
//! 3. les gabarits Blueprint (`src/**/*.blp`), compilés en XML GTK ;
//! 4. le tout, empaqueté selon `data/resources.gresource.xml` ;
//! 5. le schéma des préférences (`data/*.gschema.xml`), compilé pour GSettings.
//!
//! Il transmet aussi au compilateur les réglages de `.env` (adresse de l'API,
//! client Google).

use std::path::{Path, PathBuf};
use std::process::Command;
use std::{env, fs};

use serde_json::Value;

const TOKENS: &str = "docs/design-tokens.json";

fn main() {
    println!("cargo:rerun-if-changed={TOKENS}");
    println!("cargo:rerun-if-changed=data");
    println!("cargo:rerun-if-changed=src");

    let out = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR est défini par Cargo"));

    embed_configuration();

    let tokens: Value =
        serde_json::from_str(&read(Path::new(TOKENS))).expect("tokens JSON valides");
    fs::write(out.join("tokens.rs"), tokens_rust(&tokens)).expect("écriture de tokens.rs");

    let mut style = tokens_css(&tokens);
    let mut sheets = files_with_extension(Path::new("data/style"), "css");
    sheets.extend(files_with_extension(Path::new("src"), "css"));
    for sheet in sheets {
        style.push_str(&format!("\n/* {} */\n", sheet.display()));
        style.push_str(&read(&sheet));
    }
    fs::write(out.join("style.css"), style).expect("écriture de style.css");

    compile_blueprints(&out.join("ui"));
    compile_schemas(&out.join("schemas"));

    let out = out.to_str().expect("OUT_DIR est en UTF-8");
    glib_build_tools::compile_resources(
        &[out, "data"],
        "data/resources.gresource.xml",
        "overkill.gresource",
    );
}

/// Convertit les tokens en CSS : variables du thème clair sur `:root`, valeurs
/// du thème nuit dans une media query, et une classe `.t-<style>` par style de texte.
fn tokens_css(tokens: &Value) -> String {
    let mut clair = Vec::new();
    let mut nuit = Vec::new();

    for (family, content) in tokens.as_object().expect("objet racine") {
        if family == "type" {
            continue;
        }
        let Some(list) = content.get("tokens").and_then(Value::as_array) else {
            continue;
        };
        for token in list {
            let name = text(token, "name");
            match &token["value"] {
                Value::String(value) => clair.push(format!("  --{name}: {value};")),
                Value::Object(themes) => {
                    let base = themes["clair"].as_str().expect("valeur du thème clair");
                    clair.push(format!("  --{name}: {base};"));
                    if let Some(dark) = themes.get("nuit").and_then(Value::as_str)
                        && dark != base
                    {
                        nuit.push(format!("    --{name}: {dark};"));
                    }
                }
                other => panic!("valeur inattendue pour le token {name} : {other}"),
            }
        }
    }

    let families = tokens["type"]["families"]
        .as_object()
        .expect("familles de polices");
    for (name, stack) in families {
        let stack = stack.as_str().expect("pile de polices");
        clair.push(format!("  --font-{name}: {stack};"));
    }

    let mut classes = Vec::new();
    for group in tokens["type"]["groups"]
        .as_array()
        .expect("groupes de styles")
    {
        let family = text(group, "family");
        for style in group["styles"].as_array().expect("styles de texte") {
            let mut rules = vec![
                format!("font-family: var(--font-{family})"),
                format!("font-size: {}", text(style, "fontSize")),
                format!("line-height: {}", text(style, "lineHeight")),
                format!("font-weight: {}", style["fontWeight"]),
            ];
            if let Some(spacing) = style.get("letterSpacing").and_then(Value::as_str) {
                rules.push(format!("letter-spacing: {spacing}"));
            }
            classes.push(format!(
                ".t-{} {{ {}; }}",
                text(style, "name"),
                rules.join("; ")
            ));
        }
    }

    format!(
        "/* Généré depuis {TOKENS} : ne pas modifier. */\n:root {{\n{}\n}}\n\n@media (prefers-color-scheme: dark) {{\n  :root {{\n{}\n  }}\n}}\n\n{}\n",
        clair.join("\n"),
        nuit.join("\n"),
        classes.join("\n"),
    )
}

/// Expose les durées en constantes Rust (`DURATION_THEME_MS`), pour les
/// animations pilotées par le code plutôt que par la CSS. `src/tokens.rs` les inclut.
fn tokens_rust(tokens: &Value) -> String {
    let mut lines = vec![format!("// Généré depuis {TOKENS} : ne pas modifier.")];
    for token in tokens["duration"]["tokens"].as_array().expect("durées") {
        let name = text(token, "name").replace('-', "_").to_uppercase();
        let milliseconds: u32 = text(token, "value")
            .strip_suffix("ms")
            .and_then(|value| value.parse().ok())
            .expect("durée en millisecondes");
        lines.push(format!("pub const {name}_MS: u32 = {milliseconds};"));
    }
    lines.join("\n") + "\n"
}

/// Compile tous les gabarits de `src/` en `.ui`, en gardant leur chemin relatif.
fn compile_blueprints(target: &Path) {
    let blueprints = files_with_extension(Path::new("src"), "blp");
    let output = Command::new("blueprint-compiler")
        .arg("batch-compile")
        .arg(target)
        .arg("src")
        .args(&blueprints)
        .output()
        .expect("blueprint-compiler est installé (paquet blueprint-compiler)");
    if !output.status.success() {
        panic!(
            "blueprint-compiler a échoué :\n{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr),
        );
    }
}

/// Les réglages lus à la compilation par `src/config.rs`.
const CONFIGURATION: [&str; 3] = [
    "OVERKILL_API_URL",
    "OVERKILL_GOOGLE_CLIENT_ID",
    "OVERKILL_GOOGLE_CLIENT_SECRET",
];

/// Passe au compilateur les réglages de `.env` (ignoré par git). Une variable
/// d'environnement déjà définie l'emporte sur le fichier.
fn embed_configuration() {
    for key in CONFIGURATION {
        println!("cargo:rerun-if-env-changed={key}");
    }
    let file = Path::new(".env");
    // Un fichier absent ne se surveille pas : Cargo relancerait ce script à chaque build.
    if !file.exists() {
        return;
    }
    println!("cargo:rerun-if-changed=.env");

    for line in read(file).lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let (key, value) = (key.trim(), value.trim().trim_matches('"'));
        if CONFIGURATION.contains(&key) && !value.is_empty() && env::var_os(key).is_none() {
            println!("cargo:rustc-env={key}={value}");
        }
    }
}

/// Compile le schéma des préférences. `src/settings.rs` embarque le résultat.
fn compile_schemas(target: &Path) {
    fs::create_dir_all(target).expect("création du dossier des schémas");
    let status = Command::new("glib-compile-schemas")
        .arg("--strict")
        .arg("--targetdir")
        .arg(target)
        .arg("data")
        .status()
        .expect("glib-compile-schemas est installé (paquet libglib2.0-bin)");
    assert!(status.success(), "glib-compile-schemas a échoué");
}

/// Les fichiers de `dir` (récursif) qui portent l'extension donnée, triés.
fn files_with_extension(dir: &Path, extension: &str) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut pending = vec![dir.to_path_buf()];
    while let Some(current) = pending.pop() {
        for entry in fs::read_dir(&current).unwrap_or_else(|e| panic!("{}: {e}", current.display()))
        {
            let path = entry.expect("entrée de dossier lisible").path();
            if path.is_dir() {
                pending.push(path);
            } else if path.extension().is_some_and(|e| e == extension) {
                found.push(path);
            }
        }
    }
    found.sort();
    found
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value[key]
        .as_str()
        .unwrap_or_else(|| panic!("champ texte « {key} » attendu dans {value}"))
}
