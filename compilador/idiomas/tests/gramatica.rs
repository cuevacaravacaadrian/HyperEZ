//! La gramática de resaltado de VS Code debe reconocer las palabras clave de todos los idiomas incluidos.

#[test]
fn gramatica_contiene_todas_las_palabras_clave() {
    let ruta = concat!(env!("CARGO_MANIFEST_DIR"), "/../../editores/vscode/syntaxes/hez.tmLanguage.json");
    let gramatica = std::fs::read_to_string(ruta).unwrap_or_default();
    assert!(!gramatica.is_empty());
    for idioma in idiomas::incluidos() {
        for (texto, _) in idioma.palabras() {
            let alternativa_media = format!("|{texto}|");
            let inicio = format!(":{texto}|");
            let fin = format!("|{texto})");
            assert!(
                gramatica.contains(&alternativa_media) || gramatica.contains(&inicio) || gramatica.contains(&fin),
                "keyword `{texto}` ({}) missing from the grammar",
                idioma.codigo
            );
        }
    }
}
