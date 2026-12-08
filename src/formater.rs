use std::path::Path;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Filtype {
    Video,
    Animasjon,
    Lyd,
    Bilde,
    Heif,
    Bildeprosjekt,
    Tekstdokument,
    Regneark,
    Presentasjon,
    Tegning,
    Pdf,
}

const FILTYPER: &[(Filtype, &[&str])] = &[
    (Filtype::Video, &["mp4", "m4v", "mkv", "mov", "avi", "webm", "wmv", "flv", "mpg", "mpeg", "ts", "m2ts", "3gp", "ogv"]),
    (Filtype::Animasjon, &["gif", "apng"]),
    (Filtype::Lyd, &["mp3", "wav", "flac", "m4a", "aac", "ogg", "oga", "opus", "aif", "aiff", "aifc", "wma", "ac3", "amr", "mka", "au", "caf", "wv", "ape"]),
    (Filtype::Bilde, &["png", "jpg", "jpeg", "jfif", "webp", "bmp", "tif", "tiff", "avif", "ico", "tga", "qoi", "pbm", "pgm", "ppm", "j2k", "jp2", "jxl", "psd"]),
    (Filtype::Heif, &["heic", "heif"]),
    (Filtype::Bildeprosjekt, &["kra", "ora"]),
    (Filtype::Tekstdokument, &["txt", "doc", "docx", "odt", "rtf", "fodt", "ott", "dot", "dotx", "docm", "wpd", "wps", "abw", "sxw", "pages", "md", "markdown"]),
    (Filtype::Regneark, &["xls", "xlsx", "ods", "csv", "tsv", "fods", "ots", "xlt", "xltx", "xlsm", "xlsb", "sxc", "numbers", "gnumeric", "dbf", "dif", "slk"]),
    (Filtype::Presentasjon, &["ppt", "pptx", "odp", "fodp", "otp", "pps", "ppsx", "pot", "potx", "pptm", "sxi", "key"]),
    (Filtype::Tegning, &["odg", "fodg", "otg", "vsd", "vsdx", "sxd"]),
    (Filtype::Pdf, &["pdf"]),
];

const VIDEO_UT: &[&str] = &["mp4", "mkv", "mov", "webm", "avi", "mpg", "ts", "ogv"];
const LYD_UT: &[&str] = &["mp3", "wav", "flac", "m4a", "aac", "ogg", "opus", "aiff", "ac3", "wma"];
const BILDE_UT: &[&str] = &["png", "jpg", "webp", "bmp", "tiff", "gif", "avif", "tga", "ppm", "qoi"];
const BILDE_EKSTRA_UT: &[&str] = &["ico", "heic"];
const TEKST_UT: &[&str] = &["pdf", "docx", "odt", "doc", "rtf", "txt", "fodt", "epub", "md"];
const ARK_UT: &[&str] = &["pdf", "xlsx", "ods", "xls", "csv", "tsv", "fods"];
const PRESENTASJON_UT: &[&str] = &["pdf", "pptx", "odp", "ppt", "fodp"];
const TEGNING_UT: &[&str] = &["pdf", "odg", "fodg", "svg", "png", "jpg", "webp"];

pub fn innganger() -> Vec<&'static str> {
    FILTYPER.iter().flat_map(|(_, filer)| filer.iter().copied()).collect()
}

pub fn filtype(sti: &Path) -> Option<Filtype> {
    let endelse = endelse(sti);
    FILTYPER.iter().find_map(|&(type_, filer)| filer.contains(&endelse.as_str()).then_some(type_))
}

pub fn endelse(sti: &Path) -> String {
    sti.extension().and_then(|ext| ext.to_str()).unwrap_or_default().to_ascii_lowercase()
}

pub fn utformater_for(sti: &Path) -> Vec<&'static str> {
    use Filtype::*;

    let endelse = endelse(sti);
    let kanonisk = match endelse.as_str() {
        "m4v" => "mp4",
        "jpeg" | "jfif" => "jpg",
        "tif" => "tiff",
        "heif" => "heic",
        "mpeg" => "mpg",
        "m2ts" => "ts",
        "oga" => "ogg",
        "aif" | "aifc" => "aiff",
        "markdown" => "md",
        annet => annet,
    };
    let grupper: &[&[&str]] = match filtype(sti) {
        Some(Video) => &[VIDEO_UT, LYD_UT, BILDE_UT, BILDE_EKSTRA_UT],
        Some(Animasjon) => &[VIDEO_UT, BILDE_UT, BILDE_EKSTRA_UT],
        Some(Lyd) => &[LYD_UT],
        Some(Bilde | Heif | Bildeprosjekt) => &[BILDE_UT, BILDE_EKSTRA_UT],
        Some(Tekstdokument) => &[TEKST_UT],
        Some(Regneark) => &[ARK_UT],
        Some(Presentasjon) => &[PRESENTASJON_UT],
        Some(Tegning) => &[TEGNING_UT],
        Some(Pdf) => &[&["txt"]],
        None => &[],
    };

    grupper.iter().flat_map(|gruppe| gruppe.iter().copied())
        .filter(|&utformat| utformat != kanonisk)
        .collect()
}
