use std::{io, path::Path, process::Command};

use crate::{finn_ffmpeg, installer_med_winget, programfeil};

pub fn konverter(
    input: &Path,
    output: &Path,
    format: &str,
    sett_status: &impl Fn(&str),
) -> io::Result<()> {
    let (kodere, argumenter): (&[&str], &[&str]) = match format {
        "png" => (&["png"], &["-frames:v", "1", "-c:v", "png"]),
        "jpg" => (&["mjpeg"], &["-frames:v", "1", "-c:v", "mjpeg"]),
        "webp" => (&["libwebp"], &["-frames:v", "1", "-c:v", "libwebp"]),
        "bmp" => (&["bmp"], &["-frames:v", "1", "-c:v", "bmp"]),
        "tiff" => (&["tiff"], &["-frames:v", "1", "-c:v", "tiff"]),
        "tga" => (&["targa"], &["-frames:v", "1", "-c:v", "targa"]),
        "ppm" => (&["ppm"], &["-frames:v", "1", "-c:v", "ppm"]),
        "qoi" => (&["qoi"], &["-frames:v", "1", "-c:v", "qoi"]),
        "avif" => (&["libaom-av1"], &["-frames:v", "1", "-c:v", "libaom-av1", "-still-picture", "1"]),
        "gif" if matches!(crate::formater::filtype(input), Some(crate::Filtype::Video | crate::Filtype::Animasjon)) => {
            (&["gif"], &["-vf", "fps=12", "-an", "-c:v", "gif"])
        }
        "gif" => (&["gif"], &["-frames:v", "1", "-c:v", "gif"]),
        "mp4" | "mkv" | "mov" => (
            &["libx264", "aac"],
            &["-map", "0:V:0", "-map", "0:a:0?", "-vf", "pad=ceil(iw/2)*2:ceil(ih/2)*2",
              "-c:v", "libx264", "-pix_fmt", "yuv420p", "-c:a", "aac"],
        ),
        "webm" => (
            &["libvpx-vp9", "libopus"],
            &["-map", "0:V:0", "-map", "0:a:0?", "-c:v", "libvpx-vp9",
              "-b:v", "0", "-crf", "33", "-pix_fmt", "yuv420p", "-c:a", "libopus"],
        ),
        "avi" => (
            &["mpeg4", "libmp3lame"],
            &["-map", "0:V:0", "-map", "0:a:0?", "-vf", "pad=ceil(iw/2)*2:ceil(ih/2)*2",
              "-c:v", "mpeg4", "-q:v", "5", "-c:a", "libmp3lame", "-ac", "2"],
        ),
        "mpg" => (
            &["mpeg2video", "mp2"],
            &["-map", "0:V:0", "-map", "0:a:0?", "-vf", "pad=ceil(iw/2)*2:ceil(ih/2)*2",
              "-r", "25", "-c:v", "mpeg2video", "-c:a", "mp2", "-ac", "2"],
        ),
        "ts" => (
            &["libx264", "aac"],
            &["-map", "0:V:0", "-map", "0:a:0?", "-vf", "pad=ceil(iw/2)*2:ceil(ih/2)*2",
              "-c:v", "libx264", "-pix_fmt", "yuv420p", "-c:a", "aac", "-f", "mpegts"],
        ),
        "ogv" => (
            &["libtheora", "libvorbis"],
            &["-map", "0:V:0", "-map", "0:a:0?", "-c:v", "libtheora", "-q:v", "6", "-c:a", "libvorbis"],
        ),
        "mp3" => (&["libmp3lame"], &["-map", "0:a:0", "-c:a", "libmp3lame", "-q:a", "2", "-ac", "2"]),
        "wav" => (&["pcm_s16le"], &["-map", "0:a:0", "-c:a", "pcm_s16le"]),
        "flac" => (&["flac"], &["-map", "0:a:0", "-c:a", "flac"]),
        "m4a" | "aac" => (&["aac"], &["-map", "0:a:0", "-c:a", "aac", "-b:a", "192k", "-ac", "2"]),
        "ogg" => (&["libvorbis"], &["-map", "0:a:0", "-c:a", "libvorbis", "-q:a", "5"]),
        "opus" => (&["libopus"], &["-map", "0:a:0", "-c:a", "libopus", "-b:a", "128k", "-ac", "2"]),
        "aiff" => (&["pcm_s16be"], &["-map", "0:a:0", "-c:a", "pcm_s16be"]),
        "ac3" => (&["ac3"], &["-map", "0:a:0", "-c:a", "ac3", "-b:a", "192k", "-ar", "48000", "-ac", "2"]),
        "wma" => (&["wmav2"], &["-map", "0:a:0", "-c:a", "wmav2", "-b:a", "192k", "-ac", "2"]),
        _ => return Err(io::Error::new(io::ErrorKind::InvalidInput, "Ukjent FFmpeg-utformat.")),
    };

    let ffmpeg = match finn_ffmpeg(kodere) {
        Some(sti) => sti,
        None => {
            sett_status("Installerer FFmpeg med WinGet …");
            let installasjon = installer_med_winget("Gyan.FFmpeg", "user");
            match finn_ffmpeg(kodere) {
                Some(sti) => sti,
                None => {
                    installasjon?;
                    return Err(io::Error::new(
                        io::ErrorKind::NotFound,
                        format!("Fant ikke FFmpeg med støtte for {}.", kodere.join(", ")),
                    ));
                }
            }
        }
    };

    sett_status("Konverterer med FFmpeg …");
    let mut kommando = Command::new(ffmpeg);
    kommando
        .args(["-hide_banner", "-loglevel", "error", "-nostdin", "-n"])
        .args(["-protocol_whitelist", "file,pipe", "-i"])
        .arg(input)
        .args(argumenter);
    let svar = kommando.arg(output).output()?;

    if !svar.status.success() || !svar.stderr.is_empty() {
        let detaljer = String::from_utf8_lossy(&svar.stderr);
        if argumenter.starts_with(&["-map", "0:a:0"]) && detaljer.contains("matches no streams") {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Fila har ikke et lydspor som kan konverteres.",
            ));
        }
        return Err(programfeil("FFmpeg", &svar));
    }
    Ok(())
}
