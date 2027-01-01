//! Check disk sources without relinking the harness when a shader changes.
//! Engine imports and the final GPU module still require a capture.
use std::{collections::HashSet, fs, path::Path};
use wesl::{
    Feature, Features,
    pass::condcomp,
    syntax::{GlobalDeclaration, Statement, TranslationUnit},
};

fn check_bindings(mut unit: TranslationUnit, features: &Features) -> Result<(), String> {
    // WESL inlines enabled @if groups. Two branches can parse separately
    // but introduce conflicting locals when used by the same material.
    condcomp(&mut unit, features).map_err(|e| e.to_string())?;
    for declaration in &unit.global_declarations {
        let GlobalDeclaration::Function(f) = declaration.node() else {
            continue;
        };
        let names =
            f.parameters
                .iter()
                .map(|arg| &arg.ident)
                .chain(
                    f.body
                        .statements
                        .iter()
                        .filter_map(|statement| match statement.node() {
                            Statement::Declaration(local) => Some(&local.ident),
                            _ => None,
                        }),
                );
        let mut seen = HashSet::new();
        for name in names {
            if !seen.insert(name.to_string()) {
                return Err(format!("{} redeclares {name} in its body", f.ident));
            }
        }
    }
    Ok(())
}

#[test]
fn shipped_modules_parse_and_expose_a_stage() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/shaders");
    let mut paths = fs::read_dir(&root)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|p| p.extension().is_some_and(|ext| ext == "wesl"))
        .collect::<Vec<_>>();
    paths.sort_unstable();
    assert!(!paths.is_empty(), "no shader sources in {}", root.display());
    for path in paths {
        let code = fs::read_to_string(&path).unwrap();
        let unit = code
            .parse::<TranslationUnit>()
            .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        assert!(
            unit.global_declarations.iter().any(|decl| {
                matches!(decl.node(), GlobalDeclaration::Function(f)
                    if f.attributes.iter().any(|a| a.is_entry_point()))
            }),
            "{} has no entry point",
            path.display()
        );
        // Only expand files that use conditional statements. Cover
        // simultaneous vertex channels and the no-attribute fallback.
        if code.contains("@if") {
            for default in [Feature::Disable, Feature::Enable] {
                let flags = Features {
                    default,
                    ..Default::default()
                };
                check_bindings(unit.clone(), &flags)
                    .unwrap_or_else(|error| panic!("{} ({default:?}): {error}", path.display()));
            }
        }
    }
}

#[test]
fn conditional_locals_share_the_function_scope() {
    let code = "fn f() { @if(A) { let u = 0.; } @if(B) { let u = 1.; } }";
    let mut flags = Features::new();
    for (a, b) in [(false, false), (true, false), (false, true), (true, true)] {
        flags.set("A", a);
        flags.set("B", b);
        let result = check_bindings(code.parse().unwrap(), &flags);
        assert_eq!(result.is_err(), a && b);
    }
}
