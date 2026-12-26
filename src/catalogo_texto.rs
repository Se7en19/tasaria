//! Normalización del texto de la tarifa. La usan `build.rs`, que deja listos los textos en el programa,
//! y `catalogo.rs`, que la aplica a lo que escribe la persona.

/// Minúsculas y sin acentos. Lo que no es letra ni cifra se vuelve espacio.
pub fn normaliza(s: &str) -> String {
    s.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'á' => 'a',
            'é' => 'e',
            'í' => 'i',
            'ó' => 'o',
            'ú' | 'ü' => 'u',
            'ñ' => 'n',
            c if c.is_alphanumeric() => c,
            _ => ' ',
        })
        .collect()
}

/// Palabras de `s`, sin acentos, cada una precedida por un espacio.
pub fn palabras_de(s: &str) -> String {
    normaliza(s)
        .split_whitespace()
        .flat_map(|p| [" ", p])
        .collect()
}
