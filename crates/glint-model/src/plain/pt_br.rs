//! Plain-language search builds descriptions outside the gettext catalog. Localize the
//! display only, keeping the original query, file names, artist names and tags intact.

fn period(when: &str) -> String {
    let (n, unit) = when.split_once(' ').unwrap_or(("1", when));
    let term = match (unit.trim_end_matches('s'), n == "1") {
        ("hour", true) => "hora",
        ("hour", false) => "horas",
        ("day", true) => "dia",
        ("day", false) => "dias",
        ("week", true) => "semana",
        ("week", false) => "semanas",
        ("month", true) => "mês",
        ("month", false) => "meses",
        ("year", true) => "ano",
        ("year", false) => "anos",
        _ => return when.to_owned(),
    };
    format!("{} {term}", n.replace('.', ","))
}

pub(super) fn chip(filter: &str, text: &str) -> String {
    // These values can contain user input. Only replace their fixed prefixes.
    for (key, prefix, label) in [
        ("label:", "labeled ", "rótulo"),
        ("tag:", "tagged ", "tag"),
        ("artist:", "by ", "artista"),
        ("camera:", "taken with ", "câmera"),
    ] {
        if filter.starts_with(key)
            && let Some(value) = text.strip_prefix(prefix)
        {
            return format!("{label}: {value}");
        }
    }
    for (prefix, label) in [
        ("changed in the last ", "modificação nos últimos"),
        ("taken in the last ", "captura nos últimos"),
        ("older than ", "há mais de"),
    ] {
        if let Some(value) = text.strip_prefix(prefix) {
            let span = period(value.strip_prefix("a ").unwrap_or(value));
            if prefix == "older than " {
                return format!("{label} {span}");
            }
            let what = if prefix.starts_with("taken") {
                "captura"
            } else {
                "modificação"
            };
            let prep = match (span.starts_with("1 "), span.contains("hora") || span.contains("semana")) {
                (true, true) => "na última",
                (true, false) => "no último",
                (false, true) => "nas últimas",
                (false, false) => "nos últimos",
            };
            return format!("{what} {prep} {}", span.strip_prefix("1 ").unwrap_or(&span));
        }
    }
    for (prefix, label) in [
        ("taken in ", "captura em"),
        ("over ", "mais de"),
        ("under ", "menos de"),
        ("at least ", "no mínimo"),
        ("at most ", "no máximo"),
        ("longer than ", "duração acima de"),
        ("shorter than ", "duração abaixo de"),
        ("wider than ", "largura acima de"),
        ("narrower than ", "largura abaixo de"),
        ("taller than ", "altura acima de"),
    ] {
        if let Some(value) = text.strip_prefix(prefix) {
            return format!("{label} {}", value.replace('.', ","));
        }
    }
    match text {
        "photos" => "fotos",
        "videos" => "vídeos",
        "music" => "músicas",
        "documents" => "documentos",
        "spreadsheets" => "planilhas",
        "presentations" => "apresentações",
        "archives" => "arquivos compactados",
        "programs" => "programas",
        "e-books" => "livros digitais",
        "fonts" => "fontes",
        "Word documents" => "documentos do Word",
        "disk images" => "imagens de disco",
        "folders" => "pastas",
        "changed since yesterday" => "modificação nas últimas 48 horas",
        "with a comment" => "com comentário",
        "with tags" => "com tags",
        "with a label" => "com rótulo",
        _ => {
            if let Some(ext) = text.strip_suffix(" files") {
                return format!("arquivos {ext}");
            }
            return filter.to_owned();
        }
    }
    .to_owned()
}

#[test]
fn localize_search_hints_without_changing_the_query() {
    use crate::i18n::{Language, speaking};
    let words = "pdfs from last week over 5 mb";
    let result = speaking(Language::PtBr, || super::plain_query(words)).expect("recognized query");
    assert_eq!(result.query, "ext:pdf dm:7d size:>5mb");
    assert_eq!(
        result.chips,
        ["arquivos PDF", "modificação nos últimos 7 dias", "mais de 5 MB"]
    );
    assert_eq!(chip("label:Work", "labeled Work"), "rótulo: Work");
    assert_eq!(chip("dm:1d", "changed in the last day"), "modificação no último dia");
    assert_eq!(
        chip("dm:3h", "changed in the last 3 hours"),
        "modificação nas últimas 3 horas"
    );
}
