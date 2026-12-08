# RustySwap

RustySwap er en lokal filkonverterer for Windows, skrevet i Rust med Slint. Slipp en fil i vinduet eller bruk filvelgeren. Menyen viser utformatene som støttes for filtypen. Når jobben er ferdig åpner RustySwap Filutforsker med resultatfila markert.

[![Made with Slint](https://slint.dev/logo/MadeWithSlint-logo-light.svg)](https://slint.dev/)

## Bygg på Windows

Installer Rust med Windows-verktøykjeden for MSVC og Windows SDK. Åpne en terminal i prosjektmappa og kjør:

```powershell
cargo run
```

Bygg en releaseversjon med:

```powershell
cargo build --release
```

Programfila ligger i `target/release/rustyswap.exe`.

## Konverteringer

[Konverteringslisten](konverteringsliste.md) viser tilgjengelige utformater for hver filendelse. Den dekker blant annet TXT ↔ DOCX, MP3 ↔ WAV, MP4 → MP3, HEIC → JPG og KRA → PNG. PDF → TXT henter tekst som allerede finnes i PDF-en.

FFmpeg, LibreOffice og ImageMagick kjøres lokalt. Ved behov prøver RustySwap å installere verktøyet med Windows Package Manager (WinGet). Første installasjon trenger internett, og Windows kan be om administratorrettigheter. Etter installasjonen kan konverteringen kjøres frakoblet. Appen laster ikke opp filene som konverteres.

## Avhengigheter og lisenser

FFmpeg, LibreOffice og ImageMagick installeres separat og følger ikke med dette kildeprosjektet. Se de aktuelle vilkårene for [Slint](https://github.com/slint-ui/slint/blob/master/LICENSE.md), [FFmpeg](https://ffmpeg.org/legal.html), [LibreOffice](https://www.libreoffice.org/licenses/) og [ImageMagick](https://imagemagick.org/license/).
