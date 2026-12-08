use std::{
    cell::RefCell,
    env,
    ffi::OsString,
    io,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::{Command, Output},
    rc::Rc,
    thread,
};

use rfd::FileDialog;
use slint::winit_030::{winit::event::WindowEvent, EventResult, WinitWindowAccessor};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

mod bilder;
mod dokument;
mod ffmpeg;
mod formater;
use formater::{filtype, utformater_for, Filtype};

slint::slint! {
    #[edition = "1.19"]
    import { Button, ComboBox, VerticalBox } from "std-widgets.slint";

    export component App inherits Window {
        title: "RustySwap";
        icon: @image-url("icon.png");
        preferred-width: 520px;
        preferred-height: 330px;

        in property <string> filsti;
        in property <string> lagres;
        in property <string> status;
        in property <bool> konverterer;
        in property <[string]> utformater;
        in-out property <int> format-indeks: -1;

        callback velg-fil();
        callback velg-output();
        callback convert-fil();

        VerticalBox {
            Rectangle {
                min-height: 90px;
                border-width: 1px;
                border-radius: 6px;
                border-color: #999999;

                Text {
                    text: root.filsti == "" ? "Slipp en fil i vinduet" : root.filsti;
                    x: 12px;
                    y: 8px;
                    width: parent.width - 24px;
                    height: parent.height - 16px;
                    wrap: word-wrap;
                    horizontal-alignment: center;
                    vertical-alignment: center;
                }
            }

            Button {
                text: "Velg fil …";
                enabled: !root.konverterer;
                clicked => { root.velg-fil(); }
            }

            Text { text: "Utformat"; }

            formatvelger := ComboBox {
                model: root.utformater;
                current-index <=> root.format-indeks;
                enabled: root.filsti != "" && !root.konverterer;
            }

            Text {
                text: root.lagres == "" ? "Lagrer ved siden av originalfila" : root.lagres;
                wrap: word-wrap;
            }

            Button {
                text: "Velg lagringsmappe …";
                enabled: !root.konverterer;
                clicked => { root.velg-output(); }
            }

            Button {
                text: "Konverter";
                enabled: root.format-indeks >= 0 && !root.konverterer;
                clicked => { root.convert-fil(); }
            }

            Text {
                text: root.status;
                wrap: word-wrap;
            }
        }
    }
}

#[derive(Default)]
struct Filvalg {
    input: Option<PathBuf>,
    lagringsmappe: Option<PathBuf>,
}

fn sett_innfil(app: &App, valg: &RefCell<Filvalg>, sti: &Path) {
    let (input, formater, status) = if !sti.is_file() {
        (None, Vec::new(), "Velg en fil.")
    } else {
        let formater = utformater_for(sti);
        if formater.is_empty() {
            (None, formater, "Denne filtypen støttes ikke.")
        } else {
            (Some(sti), formater, "")
        }
    };

    valg.borrow_mut().input = input.map(Path::to_path_buf);
    let visningssti = input.map(|sti| sti.to_string_lossy().into_owned());
    app.set_filsti(visningssti.unwrap_or_default().into());

    let modell: Vec<SharedString> = formater.iter().map(|&format| format.into()).collect();
    app.set_format_indeks(-1);
    app.set_utformater(ModelRc::new(VecModel::from(modell)));
    app.set_format_indeks(if formater.is_empty() { -1 } else { 0 });
    app.set_status(status.into());
}

fn finn_ffmpeg(kodere: &[&str]) -> Option<PathBuf> {
    let mut kandidater = Vec::new();

    if let Ok(appsti) = env::current_exe() {
        kandidater.push(appsti.with_file_name("ffmpeg.exe"));
    }

    if let Some(appdata) = env::var_os("LOCALAPPDATA") {
        kandidater.push(PathBuf::from(appdata).join(r"Microsoft\WinGet\Links\ffmpeg.exe"));
    }

    if let Some(programfiler) = env::var_os("ProgramFiles") {
        kandidater.push(PathBuf::from(programfiler).join(r"WinGet\Links\ffmpeg.exe"));
    }

    if let Some(path) = env::var_os("PATH") {
        kandidater.extend(env::split_paths(&path).map(|mappe| mappe.join("ffmpeg.exe")));
    }

    kandidater
        .into_iter()
        .filter(|sti| sti.is_absolute())
        .find(|sti| {
            let Ok(svar) = Command::new(sti).args(["-hide_banner", "-encoders"]).output() else {
                return false;
            };

            let liste = String::from_utf8_lossy(&svar.stdout);
            svar.status.success()
                && kodere.iter().all(|&koder| {
                    liste
                        .lines()
                        .any(|linje| linje.split_whitespace().nth(1) == Some(koder))
                })
        })
}

fn installer_med_winget(pakke: &str, omfang: &str) -> io::Result<()> {
    let mut kommando = Command::new("winget.exe");
    kommando.args([
            "install",
            "--id",
            pakke,
            "--exact",
            "--source",
            "winget",
            "--scope",
            omfang,
            "--silent",
            "--no-upgrade",
            "--accept-source-agreements",
            "--accept-package-agreements",
            "--disable-interactivity",
        ]);

    let svar = kommando.output().map_err(|feil| {
            io::Error::new(
                feil.kind(),
                format!("Kunne ikke starte WinGet. Sjekk Windows App Installer: {feil}"),
            )
        })?;

    if svar.status.success() {
        return Ok(());
    }

    eprintln!("{}", String::from_utf8_lossy(&svar.stdout));
    eprintln!("{}", String::from_utf8_lossy(&svar.stderr));
    Err(io::Error::other(format!(
        "Kunne ikke installere {pakke} ({}). Se terminalen for detaljer.",
        svar.status
    )))
}

fn finn_libreoffice() -> Option<PathBuf> {
    let mut kandidater = Vec::new();

    if let Ok(appsti) = env::current_exe() {
        kandidater.push(appsti.with_file_name("soffice.com"));
        if let Some(mappe) = appsti.parent() {
            kandidater.push(mappe.join(r"LibreOffice\program\soffice.com"));
        }
    }

    for variabel in ["ProgramW6432", "ProgramFiles", "ProgramFiles(x86)"] {
        if let Some(mappe) = env::var_os(variabel) {
            kandidater.push(PathBuf::from(mappe).join(r"LibreOffice\program\soffice.com"));
        }
    }

    if let Some(path) = env::var_os("PATH") {
        kandidater.extend(env::split_paths(&path).map(|mappe| mappe.join("soffice.com")));
    }

    kandidater
        .into_iter()
        .filter(|sti| sti.is_absolute() && sti.is_file())
        .find(|sti| {
            Command::new(sti)
                .arg("--version")
                .output()
                .is_ok_and(|svar| svar.status.success())
        })
}

fn vis_i_filutforsker(fil: &Path) -> io::Result<()> {
    let fil = std::path::absolute(fil)?;
    let mut argument = OsString::from("/select,\"");
    argument.push(fil.as_os_str());
    argument.push("\"");
    Command::new("explorer.exe").raw_arg(argument).spawn()?;
    Ok(())
}

fn programfeil(program: &str, svar: &Output) -> io::Error {
    let stderr = String::from_utf8_lossy(&svar.stderr);
    let stdout = String::from_utf8_lossy(&svar.stdout);
    eprintln!("{program}: {}\n{stderr}{stdout}", svar.status);

    let melding = stderr
        .lines()
        .chain(stdout.lines())
        .find(|linje| !linje.trim().is_empty());
    io::Error::other(match melding {
        Some(detalj) => format!("{program}: {detalj}"),
        None => format!("{program} lagde ingen brukbar målfil ({}).", svar.status),
    })
}

fn konverter(
    input: &Path,
    output: &Path,
    format: &str,
    sett_status: impl Fn(&str),
) -> io::Result<()> {
    if !utformater_for(input).contains(&format) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Denne konverteringen støttes ikke.",
        ));
    }

    if output.try_exists()? {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            format!("Målfilen finnes allerede: {}", output.display()),
        ));
    }

    // Skriv først til en midlertidig mappe på samme disk som målfilen.
    let mappe = output.parent().unwrap_or_else(|| Path::new("."));
    let arbeidsmappe = tempfile::tempdir_in(std::path::absolute(mappe)?)?;
    let filtype = filtype(input).ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidInput, "Ukjent inputformat.")
    })?;
    let sti = arbeidsmappe.path().join(format!("resultat.{format}"));
    let midlertidig = match filtype {
        Filtype::Tekstdokument | Filtype::Regneark | Filtype::Presentasjon | Filtype::Tegning => {
            dokument::konverter(input, arbeidsmappe.path(), format, &sett_status)?
        }
        Filtype::Pdf => {
            sett_status("Henter tekst fra PDF …");
            dokument::hent_pdf_tekst(input, &sti)?;
            sti
        }
        Filtype::Bildeprosjekt => {
            sett_status("Henter det sammensatte bildet …");
            let png = arbeidsmappe.path().join("mergedimage.png");
            bilder::hent_sammensatt_png(input, &png)?;
            match format {
                "png" => png,
                "ico" | "heic" => {
                    bilder::konverter_med_imagemagick(&png, &sti, format, &sett_status)?;
                    sti
                }
                _ => {
                    ffmpeg::konverter(&png, &sti, format, &sett_status)?;
                    sti
                }
            }
        }
        Filtype::Heif => {
            // La ImageMagick lese HEIC/HEIF. Bruk FFmpeg for de øvrige bildeformatene.
            if matches!(format, "png" | "ico") {
                bilder::konverter_med_imagemagick(input, &sti, format, &sett_status)?;
            } else {
                let png = arbeidsmappe.path().join("heif.png");
                bilder::konverter_med_imagemagick(input, &png, "png", &sett_status)?;
                ffmpeg::konverter(&png, &sti, format, &sett_status)?;
            }
            sti
        }
        Filtype::Bilde if matches!(format, "ico" | "heic") => {
            bilder::konverter_med_imagemagick(input, &sti, format, &sett_status)?;
            sti
        }
        Filtype::Video | Filtype::Animasjon if matches!(format, "ico" | "heic") => {
            let png = arbeidsmappe.path().join("bilderamme.png");
            ffmpeg::konverter(input, &png, "png", &sett_status)?;
            bilder::konverter_med_imagemagick(&png, &sti, format, &sett_status)?;
            sti
        }
        Filtype::Bilde | Filtype::Video | Filtype::Animasjon | Filtype::Lyd => {
            ffmpeg::konverter(input, &sti, format, &sett_status)?;
            sti
        }
    };

    if !midlertidig.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "Konverteringen lagde ingen målfil.",
        ));
    }

    tempfile::TempPath::try_from_path(midlertidig)?
        .persist_noclobber(output)
        .map_err(|feil| feil.error)
}

fn main() -> Result<(), slint::PlatformError> {
    slint::BackendSelector::new()
        .backend_name("winit".into())
        .select()?;

    let app = App::new()?;
    let valg = Rc::new(RefCell::new(Filvalg::default()));

    let weak = app.as_weak();
    let filvalg = Rc::clone(&valg);
    app.window().on_winit_window_event(move |_, event| {
        if let WindowEvent::DroppedFile(sti) = event {
            if let Some(app) = weak.upgrade() {
                if !app.get_konverterer() {
                    sett_innfil(&app, &filvalg, sti);
                }
            }
        }

        EventResult::Propagate
    });

    let weak = app.as_weak();
    let filvalg = Rc::clone(&valg);
    app.on_velg_fil(move || {
        let Some(app) = weak.upgrade() else {
            return;
        };

        if let Some(sti) = FileDialog::new()
            .add_filter(
                "Støttede filer",
                &formater::innganger(),
            )
            .pick_file()
        {
            sett_innfil(&app, &filvalg, &sti);
        }
    });

    let weak = app.as_weak();
    let filvalg = Rc::clone(&valg);
    app.on_velg_output(move || {
        let Some(app) = weak.upgrade() else {
            return;
        };

        if let Some(mappe) = FileDialog::new().pick_folder() {
            app.set_lagres(mappe.to_string_lossy().as_ref().into());
            filvalg.borrow_mut().lagringsmappe = Some(mappe);
        }
    });

    let weak = app.as_weak();
    app.on_convert_fil(move || {
        let Some(app) = weak.upgrade() else {
            return;
        };

        if app.get_konverterer() {
            return;
        }

        let (input, lagringsmappe) = {
            let valg = valg.borrow();
            let Some(input) = valg.input.clone() else {
                app.set_status("Velg en fil først.".into());
                return;
            };
            (input, valg.lagringsmappe.clone())
        };

        let format = usize::try_from(app.get_format_indeks())
            .ok()
            .and_then(|indeks| utformater_for(&input).get(indeks).copied());
        let Some(format) = format else {
            app.set_status("Velg et gyldig utformat.".into());
            return;
        };

        let Some(navn) = input.file_stem() else {
            app.set_status("Kunne ikke lese filnavnet.".into());
            return;
        };

        let mut filnavn = navn.to_os_string();
        filnavn.push("-konvertert.");
        filnavn.push(format);
        let mappe = lagringsmappe
            .as_deref()
            .or_else(|| input.parent())
            .unwrap_or_else(|| Path::new("."));
        let output = mappe.join(filnavn);

        app.set_konverterer(true);
        app.set_status("Sjekker konverteringsverktøy …".into());

        let weak = app.as_weak();
        let jobb = thread::Builder::new().spawn(move || {
            let resultat = konverter(&input, &output, format, |melding| {
                let melding = melding.to_owned();
                let _ = weak.upgrade_in_event_loop(move |app| {
                    app.set_status(melding.into());
                });
            });

            let status = match resultat {
                Ok(()) => match vis_i_filutforsker(&output) {
                    Ok(()) => format!("Lagret i {}", output.display()),
                    Err(feil) => format!(
                        "Lagret i {}, men kunne ikke åpne Filutforsker: {feil}",
                        output.display()
                    ),
                },
                Err(feil) => feil.to_string(),
            };

            let _ = weak.upgrade_in_event_loop(move |app| {
                app.set_status(status.into());
                app.set_konverterer(false);
            });
        });

        if let Err(feil) = jobb {
            app.set_status(format!("Kunne ikke starte konverteringen: {feil}").into());
            app.set_konverterer(false);
        }
    });

    app.run()
}
