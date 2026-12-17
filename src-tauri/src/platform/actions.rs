//! Ready-made actions that can be bound wherever a Shortcut can. They are stored
//! as `perion:<id>`; the labels and grouping live in `src/lib/actions.js`.
//!
//! Actions that empty the Trash, quit apps or move the user's files are left out
//! on purpose: an accidental touch on an earbud must not be able to do those.

use crate::i18n;
use std::net::{SocketAddr, TcpStream};
use std::process::Command;
use std::time::Duration;

pub const PREFIX: &str = "perion:";

enum Step {
    /// Arguments for `open`.
    Open(&'static [&'static str]),
    /// Opens the first of these apps that is installed.
    OpenFirst(&'static [&'static str]),
    Run(&'static str, &'static [&'static str]),
    Script(&'static str),
    Jxa(&'static str),
    /// Keys for the front app, only if it is one of these; otherwise nothing is typed.
    Browser(&'static [&'static str], &'static str),
    Brightness(f32),
    Localhost,
    Timer(u64),
}
use Step::*;

macro_rules! keys {
    ($what:literal) => {
        Script(concat!("tell application \"System Events\" to ", $what))
    };
}

macro_rules! player {
    ($command:literal) => {
        Script(concat!(
            "if application \"Spotify\" is running then\n",
            "run script \"tell application \\\"Spotify\\\" to ", $command, "\"\n",
            "else if application \"Music\" is running then\n",
            "tell application \"Music\" to ", $command, "\n",
            "end if"
        ))
    };
}

/// Runs `$body` with `dir` set to the folder of the front Finder window.
macro_rules! in_folder {
    ($body:literal) => {
        Script(concat!(
            "tell application \"Finder\"\n",
            "if (count of Finder windows) is 0 then error \"no Finder window\"\n",
            "set dir to POSIX path of (target of front Finder window as alias)\n",
            "end tell\n",
            $body
        ))
    };
}

macro_rules! terminal {
    ($command:literal) => {
        Script(concat!(
            "tell application \"Finder\"\n",
            "if (count of Finder windows) is 0 then error \"no Finder window\"\n",
            "set dir to POSIX path of (target of front Finder window as alias)\n",
            "end tell\n",
            "tell application \"Terminal\"\nactivate\n",
            "do script \"cd \" & quoted form of dir & \" && ", $command, "\"\nend tell"
        ))
    };
}

const PLAY: Step = Script(
    "try\nid of application \"Spotify\"\nset found to true\non error\nset found to false\nend try\n\
     if found then\nrun script \"tell application \\\"Spotify\\\" to play\"\n\
     else\ntell application \"Music\" to play\nend if",
);
const MIC_OFF: Step = Script("set volume input volume 0");

const SAFARI: &str = "com.apple.Safari";
const BROWSERS: &[&str] = &[
    SAFARI,
    "com.google.Chrome",
    "com.brave.Browser",
    "com.microsoft.edgemac",
    "company.thebrowser.Browser",
    "org.mozilla.firefox",
];
const CHROMIUM_AND_SAFARI: &[&str] =
    &[SAFARI, "com.google.Chrome", "com.brave.Browser", "com.microsoft.edgemac"];

fn steps(id: &str) -> Option<Vec<Step>> {
    Some(match id {
        // Computer
        "lock" => vec![keys!(r#"keystroke "q" using {control down, command down}"#)],
        "display_off" => vec![Run("pmset", &["displaysleepnow"])],
        "sleep" => vec![Run("pmset", &["sleepnow"])],
        "volume_half" => vec![Script("set volume output volume 50")],
        "mute" => vec![Script("set volume output muted (not (output muted of (get volume settings)))")],
        "mic" => vec![Script(
            "if (input volume of (get volume settings)) > 0 then\nset volume input volume 0\n\
             else\nset volume input volume 75\nend if",
        )],
        "screenshot" => vec![keys!("key code 20 using {command down, shift down}")],
        "next_window" => vec![keys!("key code 48 using {command down}")],
        "show_desktop" => vec![Script(
            "tell application \"System Events\" to set visible of (every process whose visible is true and name is not \"Finder\") to false\n\
             tell application \"Finder\"\nset collapsed of every window to true\nend tell",
        )],

        // Daily
        "calculator" => vec![Open(&["-b", "com.apple.calculator"])],
        "calendar" => vec![Open(&["-b", "com.apple.iCal"])],
        "note" => vec![Script("tell application \"Notes\"\nactivate\nshow (make new note)\nend tell")],
        "reminder" => vec![
            Open(&["-b", "com.apple.reminders"]),
            Script("delay 1\ntell application \"System Events\" to keystroke \"n\" using {command down}"),
        ],
        "find_download" => vec![Script(
            "tell application \"Finder\"\nactivate\nopen (path to downloads folder)\nend tell\ndelay 0.5\n\
             tell application \"System Events\" to keystroke \"f\" using {command down}",
        )],
        "clipboard" => vec![Script(
            "tell application \"System Events\"\nkey code 49 using {command down}\ndelay 0.5\n\
             key code 21 using {command down}\nend tell",
        )],
        "translate" => vec![
            keys!(r#"keystroke "c" using {command down}"#),
            Jxa(r#"delay(0.3);
ObjC.import('AppKit');
const text = $.NSPasteboard.generalPasteboard.stringForType($.NSPasteboardTypeString);
if (text.isNil()) throw new Error('no text');
const url = 'https://translate.google.com/?sl=auto&text=' + encodeURIComponent(text.js);
$.NSWorkspace.sharedWorkspace.openURL($.NSURL.URLWithString(url));"#),
        ],
        "qr" => vec![Jxa(r#"ObjC.import('AppKit');
ObjC.import('CoreImage');
const text = $.NSPasteboard.generalPasteboard.stringForType($.NSPasteboardTypeString);
if (text.isNil()) throw new Error('no text');
const filter = $.CIFilter.filterWithName('CIQRCodeGenerator');
filter.setValueForKey(text.dataUsingEncoding($.NSUTF8StringEncoding), 'inputMessage');
const code = filter.valueForKey('outputImage');
if (code.isNil()) throw new Error('text too long');
const image = code.imageByApplyingTransform($.CGAffineTransformMakeScale(12, 12));
const bitmap = $.NSBitmapImageRep.alloc.initWithCIImage(image);
const png = bitmap.representationUsingTypeProperties($.NSBitmapImageFileTypePNG, $());
const path = $.NSTemporaryDirectory().js + 'perion-qr.png';
if (!png.writeToFileAtomically(path, true)) throw new Error('cannot write');
$.NSWorkspace.sharedWorkspace.openURL($.NSURL.fileURLWithPath(path));"#)],
        "pdf" => vec![Script(
            "tell application \"Finder\"\nset picked to selection as alias list\nend tell\n\
             if picked is {} then error \"no file selected\"\n\
             repeat with f in picked\nset src to POSIX path of f\nset dst to src & \".pdf\"\n\
             set q to quoted form of src\nset o to quoted form of dst\n\
             do shell script \"test ! -e \" & o & \" && { /usr/bin/sips -s format pdf \" & q & \" --out \" & o & \" || { /usr/sbin/cupsfilter \" & q & \" > \" & o & \" || { rm -f \" & o & \"; false; }; }; }\"\n\
             end repeat",
        )],
        "screen_record" => vec![keys!("key code 23 using {command down, shift down}")],

        // Browser
        "new_tab" => vec![Browser(BROWSERS, r#"keystroke "t" using {command down}"#)],
        "private_window" => vec![Browser(CHROMIUM_AND_SAFARI, r#"keystroke "n" using {command down, shift down}"#)],
        "downloads" => vec![Script("tell application \"Finder\"\nactivate\nopen (path to downloads folder)\nend tell")],
        "close_tab" => vec![Browser(BROWSERS, r#"keystroke "w" using {command down}"#)],
        "google" => vec![Open(&["https://www.google.com"])],
        "copy_link" => vec![Browser(
            BROWSERS,
            "keystroke \"l\" using {command down}\ndelay 0.2\nkeystroke \"c\" using {command down}\ndelay 0.1\nkey code 53",
        )],
        "reload" => vec![Browser(BROWSERS, r#"keystroke "r" using {command down}"#)],
        "reader" => vec![Browser(&[SAFARI], r#"keystroke "r" using {command down, shift down}"#)],

        // Developer
        "vscode" => vec![Open(&["-b", "com.microsoft.VSCode"])],
        "terminal" => vec![Open(&["-b", "com.apple.Terminal"])],
        "git_status" => vec![terminal!("git status")],
        "git_pull" => vec![terminal!("git pull")],
        "dev_server" => vec![terminal!("npm run dev")],
        "localhost" => vec![Localhost],
        "docker" => vec![Open(&["-a", "Docker"])],
        "postman" => vec![Open(&["-a", "Postman"])],
        "github" => vec![in_folder!(
            "set remote to do shell script \"git -C \" & quoted form of dir & \" remote get-url origin\"\n\
             set web to do shell script \"printf %s \" & quoted form of remote & \" | sed -E -e 's#^git@github.com:#https://github.com/#' -e 's#^ssh://git@github.com/#https://github.com/#' -e 's#[.]git$##'\"\n\
             if web does not start with \"https://github.com/\" then error \"origin is not on GitHub\"\n\
             open location web"
        )],
        "ports" => vec![Script(
            "tell application \"Terminal\"\nactivate\ndo script \"lsof -nP -iTCP -sTCP:LISTEN\"\nend tell",
        )],

        // Media
        "music_play" => vec![PLAY],
        "track_next" => vec![player!("next track")],
        "track_previous" => vec![player!("previous track")],
        "music_pause" => vec![player!("pause")],
        "volume_up" => vec![Script("set volume output volume ((output volume of (get volume settings)) + 10)")],
        "youtube" => vec![Open(&["https://www.youtube.com"])],
        "movie" => vec![Brightness(1.0), Script("set volume output volume 60"), PLAY],
        "audiobook" => vec![Open(&["-b", "com.apple.iBooksX"])],

        // Combined
        "work" => vec![
            Open(&["-b", "com.microsoft.VSCode"]),
            Open(&["-b", "com.apple.Terminal"]),
            Open(&["https://www.google.com"]),
        ],
        "meeting" => vec![
            Script("set volume input volume 75"),
            OpenFirst(&["zoom.us", "Microsoft Teams", "FaceTime"]),
        ],
        // macOS has no public switch for Focus, so this opens its settings.
        "focus" => vec![Open(&["x-apple.systempreferences:com.apple.Focus-Settings.extension"]), PLAY],
        "break" => vec![PLAY, Timer(5 * 60)],
        "presentation" => vec![
            OpenFirst(&["Keynote", "Microsoft PowerPoint"]),
            Open(&["x-apple.systempreferences:com.apple.Focus-Settings.extension"]),
        ],
        "night" => vec![Brightness(-1.0), Brightness(0.25), Script("set volume output volume 25")],
        "privacy" => vec![MIC_OFF, keys!(r#"keystroke "q" using {control down, command down}"#)],
        "status" => vec![Jxa(r#"ObjC.import('AppKit');
const running = $.NSWorkspace.sharedWorkspace.runningApplications.js
  .filter((a) => a.activationPolicy == 0).map((a) => a.localizedName.js);
const app = Application.currentApplication();
app.includeStandardAdditions = true;
const net = app.doShellScript('/usr/sbin/scutil --nwi');
app.activate();
try {
  app.displayDialog(running.join('\n') + '\n\n' + net, { withTitle: 'Perion', buttons: ['OK'], defaultButton: 'OK', givingUpAfter: 20 });
} catch (e) {}"#)],
        _ => return None,
    })
}

fn output(program: &str, args: &[&str]) -> Result<String, String> {
    let out = Command::new(program).args(args).output().map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

fn perform(step: &Step) -> Result<(), String> {
    match step {
        Open(args) => output("open", args).map(drop),
        OpenFirst(apps) => {
            let opened = apps.iter().any(|app| output("open", &["-a", app]).is_ok());
            opened.then_some(()).ok_or_else(|| apps.join(", "))
        }
        Run(program, args) => output(program, args).map(drop),
        Script(script) => output("osascript", &["-e", script]).map(drop),
        Jxa(script) => output("osascript", &["-l", "JavaScript", "-e", script]).map(drop),
        Browser(allowed, keys) => {
            let front = output("osascript", &["-e", "tell application \"System Events\" to get bundle identifier of first process whose frontmost is true"])?;
            if !allowed.contains(&front.as_str()) {
                return Err(i18n::t("Öndeki uygulama desteklenen bir tarayıcı değil."));
            }
            let script = format!("tell application \"System Events\"\n{keys}\nend tell");
            output("osascript", &["-e", &script]).map(drop)
        }
        Brightness(delta) => {
            perion_lib::transport::step_brightness(*delta);
            Ok(())
        }
        Localhost => {
            let port = [1420u16, 5173, 3000, 4200, 8000, 8080].into_iter().find(|port| {
                ["127.0.0.1", "[::1]"].iter().any(|host| {
                    format!("{host}:{port}").parse::<SocketAddr>().is_ok_and(|address| {
                        TcpStream::connect_timeout(&address, Duration::from_millis(200)).is_ok()
                    })
                })
            });
            let port = port.ok_or_else(|| i18n::t("Çalışan bir yerel sunucu bulunamadı."))?;
            output("open", &[&format!("http://localhost:{port}")]).map(drop)
        }
        Timer(seconds) => {
            let seconds = *seconds;
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_secs(seconds));
                notify(&i18n::t("Mola bitti"));
                super::announce(i18n::t("Mola bitti"), i18n::code());
            });
            Ok(())
        }
    }
}

fn notify(message: &str) {
    // The text is an argument, so nothing in it is read as AppleScript.
    let script = "on run argv\ndisplay notification (item 1 of argv) with title \"Perion\"\nend run";
    let _ = output("osascript", &["-e", script, message]);
}

/// Blocks until the action is done. A failing step is reported and the rest still run.
pub fn run(id: &str) {
    let Some(steps) = steps(id) else { return };
    let errors: Vec<String> = steps.iter().filter_map(|step| perform(step).err()).collect();
    if !errors.is_empty() {
        let message = errors.join("\n");
        eprintln!("action {id}: {message}");
        notify(&format!("{}\n{message}", i18n::t("Eylem tamamlanamadı.")));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn listed() -> Vec<&'static str> {
        let catalog = include_str!("../../../src/lib/actions.js");
        catalog.split("['").skip(1).filter_map(|part| {
            let (id, rest) = part.split_once('\'')?;
            rest.starts_with(", t('").then_some(id)
        }).collect()
    }

    #[test]
    fn every_listed_action_exists() {
        let ids = listed();
        assert_eq!(ids.len(), 53);
        for id in ids {
            assert!(steps(id).is_some(), "{id}");
        }
    }

    /// Compiles without running anything.
    #[test]
    fn every_applescript_compiles() {
        let out = std::env::temp_dir().join(format!("perion-actions-{}.scpt", std::process::id()));
        let mut failures = Vec::new();
        for id in listed() {
            for step in steps(id).unwrap() {
                let (language, source) = match step {
                    Script(s) => ("AppleScript", s.to_string()),
                    Jxa(s) => ("JavaScript", s.to_string()),
                    Browser(_, k) => ("AppleScript", format!("tell application \"System Events\"\n{k}\nend tell")),
                    _ => continue,
                };
                let result = output("osacompile", &["-l", language, "-o", out.to_str().unwrap(), "-e", &source]);
                if let Err(error) = result {
                    failures.push(format!("{id}: {error}"));
                }
            }
        }
        let _ = std::fs::remove_file(out);
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }
}
