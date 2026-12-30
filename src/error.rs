//! Konum bilgisi, derleme hataları ve kaynak dosya haritası.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PartialOrd, Ord)]
pub struct Span {
    pub file: usize,
    pub line: usize,
    pub col: usize,
}

#[derive(Debug, Clone)]
pub struct Error {
    pub msg: String,
    pub span: Span,
}

impl Error {
    pub fn new(msg: impl Into<String>, span: Span) -> Self {
        Error { msg: msg.into(), span }
    }
}

/// Derlemeye katılan tüm kaynak dosyalar (0 numaralı dosya her zaman prelude'dur).
#[derive(Default)]
pub struct SourceMap {
    pub files: Vec<(String, String)>,
}

impl SourceMap {
    pub fn add(&mut self, path: String, src: String) -> usize {
        self.files.push((path, src));
        self.files.len() - 1
    }

    /// Hatayı kaynak satırı ve işaretçiyle birlikte biçimlendirir.
    pub fn render(&self, e: &Error) -> String {
        let (path, src) = match self.files.get(e.span.file) {
            Some((p, s)) => (p.as_str(), s.as_str()),
            None => ("?", ""),
        };
        let line_text = src.lines().nth(e.span.line.saturating_sub(1)).unwrap_or("");
        let num = e.span.line.to_string();
        let pad = " ".repeat(num.len());
        let caret_pad: String = line_text
            .chars()
            .take(e.span.col.saturating_sub(1))
            .map(|c| if c == '\t' { '\t' } else { ' ' })
            .collect();
        format!(
            "{}: {}\n{pad}--> {}:{}:{}\n{pad} |\n{num} | {}\n{pad} | {caret_pad}^\n",
            crate::i18n::pick("hata", "error"),
            crate::i18n::t(&e.msg),
            path,
            e.span.line,
            e.span.col,
            line_text
        )
    }
}
