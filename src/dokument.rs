use std::{io, path::{Path, PathBuf}, process::Command};

use crate::{finn_libreoffice, formater, installer_med_winget, programfeil};

pub fn konverter(
    input: &Path,
    arbeidsmappe: &Path,
    format: &str,
    sett_status: &impl Fn(&str),
) -> io::Result<PathBuf> {
    let formatfilter = match format {
        "pdf" => "pdf",
        "docx" => "docx:Office Open XML Text",
        "odt" => "odt:writer8",
        "doc" => "doc:MS Word 97",
        "rtf" => "rtf:Rich Text Format",
        "txt" => "txt:Text (encoded):UTF8",
        "fodt" => "fodt:OpenDocument Text Flat XML",
        "epub" => "epub:EPUB",
        "md" => "md:Markdown",
        "xlsx" => "xlsx:Calc Office Open XML",
        "ods" => "ods:calc8",
        "xls" => "xls:MS Excel 97",
        "csv" => "csv:Text - txt - csv (StarCalc):44,34,76,1,",
        "tsv" => "tsv:Text - txt - csv (StarCalc):9,34,76,1,",
        "fods" => "fods:OpenDocument Spreadsheet Flat XML",
        "pptx" => "pptx:Impress MS PowerPoint 2007 XML",
        "odp" => "odp:impress8",
        "ppt" => "ppt:MS PowerPoint 97",
        "fodp" => "fodp:OpenDocument Presentation Flat XML",
        "odg" => "odg:draw8",
        "fodg" => "fodg:OpenDocument Drawing Flat XML",
        "svg" => "svg:draw_svg_Export",
        "png" => "png:draw_png_Export",
        "jpg" => "jpg:draw_jpg_Export",
        "webp" => "webp:draw_webp_Export",
        _ => return Err(io::Error::new(io::ErrorKind::InvalidInput, "Ukjent dokumentutformat.")),
    };

    let libreoffice = match finn_libreoffice() {
        Some(sti) => sti,
        None => {
            sett_status("Installerer LibreOffice med WinGet …");
            let installasjon = installer_med_winget("TheDocumentFoundation.LibreOffice", "machine");
            match finn_libreoffice() {
                Some(sti) => sti,
                None => {
                    installasjon?;
                    return Err(io::Error::new(
                        io::ErrorKind::NotFound,
                        "Fant ikke LibreOffice etter installasjonen.",
                    ));
                }
            }
        }
    };

    // En egen profil lar LibreOffice konvertere selv om et vanlig vindu er åpent.
    let profil = url::Url::from_directory_path(arbeidsmappe.join("profil"))
        .map_err(|_| io::Error::other("Kunne ikke opprette en LibreOffice-profil."))?;

    sett_status("Konverterer med LibreOffice …");
    let mut kommando = Command::new(libreoffice);
    kommando.arg(format!("-env:UserInstallation={profil}")).arg("--headless");
    match formater::endelse(input).as_str() {
        "tsv" => { kommando.arg("--infilter=Text - txt - csv (StarCalc):9,34,76,1,"); }
        _ => {}
    }

    let svar = kommando
        .args(["--convert-to", formatfilter, "--outdir"])
        .arg(arbeidsmappe)
        .arg(input)
        .output()?;

    let navn = input
        .file_name()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "Ugyldig dokumentnavn."))?;
    let resultat = arbeidsmappe.join(navn).with_extension(format);
    if !svar.status.success() || !resultat.is_file() {
        return Err(programfeil("LibreOffice", &svar));
    }
    Ok(resultat)
}

// PDF-filer med et tekstlag kan leses uten LibreOffice eller nettilgang.
pub fn hent_pdf_tekst(input: &Path, output: &Path) -> io::Result<()> {
    let tekst = pdf_extract::extract_text(input)
        .map_err(|feil| io::Error::new(io::ErrorKind::InvalidData, format!("Kunne ikke lese PDF: {feil}")))?;
    if tekst.trim().is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "PDF-en har ingen lesbar tekst. Skannede sider trenger tekstgjenkjenning (OCR).",
        ));
    }
    std::fs::write(output, tekst)
}
