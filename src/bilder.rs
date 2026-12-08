use std::{
    env,
    fs::{self, File},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    process::Command,
};

use crate::{formater, installer_med_winget, programfeil};

pub fn hent_sammensatt_png(input: &Path, output: &Path) -> io::Result<()> {
    let mut arkiv = zip::ZipArchive::new(File::open(input)?)
        .map_err(|feil| io::Error::new(io::ErrorKind::InvalidData, feil))?;
    let mut bilde = arkiv
        .by_name("mergedimage.png")
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "Prosjektfila mangler mergedimage.png."))?;
    let mut signatur = [0; 8];
    bilde.read_exact(&mut signatur)?;
    if signatur != *b"\x89PNG\r\n\x1a\n" {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "Prosjektfila inneholder ikke et gyldig PNG-bilde."));
    }

    let mut output = File::create(output)?;
    output.write_all(&signatur)?;
    io::copy(&mut bilde, &mut output)?;
    Ok(())
}

fn formatnavn(endelse: &str) -> String {
    match endelse {
        "jpg" | "jpeg" | "jfif" => "JPEG".into(),
        "tif" => "TIFF".into(),
        "heif" => "HEIC".into(),
        annet => annet.to_ascii_uppercase(),
    }
}

fn finn_imagemagick(innformat: &str, utformat: &str) -> Option<PathBuf> {
    let mut kandidater = Vec::new();

    if let Ok(appsti) = env::current_exe() {
        kandidater.push(appsti.with_file_name("magick.exe"));
    }

    for variabel in ["ProgramW6432", "ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"] {
        if let Some(rot) = env::var_os(variabel) {
            let rot = PathBuf::from(rot);
            let mappe = if variabel == "LOCALAPPDATA" { rot.join("Programs") } else { rot };
            if let Ok(oppforinger) = fs::read_dir(mappe) {
                kandidater.extend(oppforinger.flatten().filter_map(|oppforing| {
                    oppforing.file_name().to_string_lossy().to_ascii_lowercase()
                        .starts_with("imagemagick")
                        .then(|| oppforing.path().join("magick.exe"))
                }));
            }
        }
    }

    if let Some(path) = env::var_os("PATH") {
        kandidater.extend(env::split_paths(&path).map(|mappe| mappe.join("magick.exe")));
    }

    kandidater.into_iter().filter(|sti| sti.is_absolute() && sti.is_file()).find(|sti| {
        let Ok(svar) = Command::new(sti).args(["identify", "-list", "format"]).output() else {
            return false;
        };
        if !svar.status.success() {
            return false;
        }
        let liste = String::from_utf8_lossy(&svar.stdout);
        let stotter = |format: &str, tilgang| {
            liste.lines().any(|linje| {
                let mut kolonner = linje.split_whitespace();
                let id = kolonner.next().unwrap_or_default().trim_end_matches('*');
                let modus = kolonner.nth(1).unwrap_or_default();
                id == format && modus.contains(tilgang)
            })
        };
        stotter(innformat, 'r') && stotter(utformat, 'w')
    })
}

pub fn konverter_med_imagemagick(
    input: &Path,
    output: &Path,
    format: &str,
    sett_status: &impl Fn(&str),
) -> io::Result<()> {
    let innformat = formatnavn(&formater::endelse(input));
    let utformat = formatnavn(format);
    let magick = match finn_imagemagick(&innformat, &utformat) {
        Some(sti) => sti,
        None => {
            sett_status("Installerer ImageMagick med WinGet …");
            let installasjon = installer_med_winget("ImageMagick.ImageMagick", "machine");
            match finn_imagemagick(&innformat, &utformat) {
                Some(sti) => sti,
                None => {
                    installasjon?;
                    return Err(io::Error::new(
                        io::ErrorKind::NotFound,
                        format!("Fant ikke ImageMagick med støtte for {innformat} → {utformat}."),
                    ));
                }
            }
        }
    };

    // [0] velger én side eller ramme fra bilder med flere sider eller rammer.
    let mut forste_bilde = input.as_os_str().to_os_string();
    forste_bilde.push("[0]");
    sett_status("Konverterer med ImageMagick …");
    let mut kommando = Command::new(magick);
    kommando.arg(forste_bilde).arg("-auto-orient");
    if format == "ico" {
        kommando.args(["-define", "icon:auto-resize=256,128,64,48,32,24,16"]);
    }
    let svar = kommando.arg(output).output()?;
    if !svar.status.success() {
        return Err(programfeil("ImageMagick", &svar));
    }
    Ok(())
}
