# SPDX-License-Identifier: GPL-2.0-only
"""Exercise the actual Windows update path of an older release using local release files only.

Run from the repository with python tests/check_legacy_update.py PATH_TO_ZIP [--from 3.1.0].
Requires the local commit of that release (see OLD), the matching built EXE and an offline Rust toolchain.
Build a disposable test executable without modifying either branch. Only the HTTP
transport is replaced. Capture the child result and run it in read-only package
check mode so the desktop, disks, hardware and network stay out of this test.
"""
import argparse
import hashlib
import io
import json
import os
import re
from pathlib import Path
import shutil
import subprocess
import tempfile
import zipfile

ROOT = Path(__file__).resolve().parents[1]
OLD = {"3.0.4": "7a67034586cbb480fcfbfd5a9fd282d287fdec2f", "3.1.0": "cb0553c2"}
TAG = re.search(r'GU_VERSION_TAG\s+"(v[^"]+)"', (ROOT / "src/version.h").read_text(encoding="utf-8")).group(1)
EXE = "Universal-GPU-Unlock.exe"

# Keep the release parser, version comparison, hash, ZIP reader, WinTrust checks,
# folder selection, update action, argument generation and launcher of the old release.
TRANSPORT = r'''
fn get(url: &str, limit: usize, _: i32, progress: &mut dyn FnMut(usize)) -> Result<Vec<u8>, LoadError> {
    let path = if url == API {
        std::env::var_os("GU_RELEASE_JSON").unwrap()
    } else {
        assert_eq!(url, std::env::var("GU_ASSET_URL").unwrap());
        std::env::var_os("GU_RELEASE_ZIP").unwrap()
    };
    let data = fs::read(path).unwrap();
    assert!(data.len() <= limit);
    progress(data.len());
    Ok(data)
}
'''

CHILD = r'''
        Ok(child) => {
            let out = child.wait_with_output().unwrap();
            assert!(out.status.success(), "package check failed: {:?}", out);
            let result: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
            assert_eq!(result["ok"], true);
            assert_eq!(result["version_tag"], found.tag);
            assert_eq!(result["firmware_tag"], found.tag);
            assert_eq!(result["language"], ctx.lang.code());
            assert_eq!(result["position"], serde_json::json!([-20,40]));
            assert_eq!(result["action"], if ctx.lang == Lang::En {serde_json::json!("stick")} else {serde_json::Value::Null});
            println!("Child checked the extracted package: {result}");
            Ok(None)
        },
'''

CASES = r'''
#[test]
fn legacy_upgrade_local() {
    use crate::app::{Action, Cmd, Event, Job};
    use crate::jobs::{self,Context};
    use crate::texts::Lang;
    use std::cell::RefCell;
    assert_eq!(VERSION_TAG, "@OLD@");
    let r = find_latest(1).unwrap().unwrap();
    assert_eq!(r.tag, "@TAG@");
    assert!(is_newer(VERSION_TAG,&r.tag));
    let dir = jobs::exe_folder();
    assert!(sys::is_good_place(&dir), "test must stay in the temporary directory");
    let first = dir.join(format!("Universal_GPU_Unlock_{}",r.tag));
    let partial = dir.join(format!("Universal_GPU_Unlock_{}.new",r.tag));

    if std::env::var_os("GU_EXPECT_OLD_REJECTION").is_some() {
        let err = load(&r, Some(&dir), &mut |_,_|{}).unwrap_err();
        assert_eq!(err,LoadError::Other("Files of @TAG@ are missing in the download.".into()));
        assert!(!first.exists() && !partial.exists());
        println!("Original ZIP rejected by 3.0.4 as expected: {err:?}");
        return;
    }
    let mut bad = r.clone();
    bad.sha256 = "0".repeat(64);
    let fail = |rel:&Release| load(rel,Some(&dir),&mut |_,_|{}).unwrap_err();
    assert!(matches!(fail(&bad), LoadError::Other(t) if t.contains("checksum")));
    bad=r.clone();
    bad.size+=1;
    assert!(matches!(fail(&bad), LoadError::Other(t) if t.contains("incomplete")));
    assert!(!first.exists() && !partial.exists());

    // A previous interrupted download may belong to the user. Never erase it.
    fs::create_dir(&partial).unwrap();
    fs::write(partial.join("keep.txt"),"untouched").unwrap();
    match load(&r,Some(&dir),&mut |_,_|{}) {
        Err(LoadError::Other(t)) => assert!(t.contains("already exists"),"{t}"),
        // Since 3.1.0 every download has a name of its own, so the old one is not in the way.
        Ok(folder) => {assert_eq!(folder,first); fs::remove_dir_all(&folder).unwrap();}
        other => panic!("{other:?}"),
    }
    assert_eq!(fs::read_to_string(partial.join("keep.txt")).unwrap(),"untouched");
    fs::rename(&partial,dir.join("old-partial")).unwrap();

    for (lang,again) in [(Lang::De,false),(Lang::En,true)] {
        let mut app = crate::app::tests::app(true,crate::app::tests::installed);
        app.lang = lang;
        app.receive(Event::Release(Some(r.clone())));
        assert!(app.newer().is_some());
        let job = if again {
            app.files = None;
            assert_eq!(app.press(Cmd::Stick),Action::None);
            app.press(Cmd::Load)
        } else {
            app.press(Cmd::Update)
        };
        let Action::Run(job @ Job::Load{..}) = job else {panic!("expected a download, got {job:?}")};
        let mut arguments = app.arguments(app.word_for(&job).as_deref());
        arguments.extend(["--pos".into(),"-20,40".into(),"--check-package".into()]);
        let ctx=Context{lang,files:None,arguments};
        let events=RefCell::new(Vec::new());
        jobs::run(job,&ctx,&|e| events.borrow_mut().push(e));
        let events=events.into_inner();
        assert!(matches!(events.last(),Some(Event::Leave)),"{events:?}");
        assert!(events.iter().any(|e|matches!(e,Event::Progress(T::DoCheck,_))));
        let target=if again {dir.join("Universal_GPU_Unlock_@TAG@_2")} else {first.clone()};
        assert!(check_folder(&target,&r.tag).is_ok());
        assert!(!has_files(&target,VERSION_TAG));
        assert!(!partial.exists());
        if !again { fs::write(first.join("keep.txt"),"original").unwrap(); }
        assert_eq!(fs::read_to_string(first.join("keep.txt")).unwrap(),"original");
    }
}
'''


def replace_once(text, old, new):
    if text.count(old) != 1:
        raise ValueError(f"Unexpected source of the old release at {old!r}")
    return text.replace(old, new)


def build_runner(base, env, old):
    files = ["src/win", "src/version.h", "src/profile.c", "src/gpu_device_ids.h",
             "AdaUnlock_SecureBoot.cer", "docs/images/brightraider-logo.png", "tools/brightraider.ico"]
    if old != "3.0.4":
        files.append("docs/hardware.json")  # built into the app since 3.1.0
    source = subprocess.check_output(["git", "archive", "--format=zip", OLD[old], *files], cwd=ROOT)
    with zipfile.ZipFile(io.BytesIO(source)) as archive:
        archive.extractall(base)
    crate = base / "src/win"
    release = crate / "src/app/release.rs"
    text = release.read_text(encoding="utf-8")
    start = text.index("struct Http(")
    end = text.index("/// Downloads a release", start)
    release.write_text(text[:start] + TRANSPORT + text[end:] + CASES.replace("@OLD@", "v" + old).replace("@TAG@", TAG), encoding="utf-8")
    jobs = crate / "src/app/jobs.rs"
    text = replace_once(jobs.read_text(encoding="utf-8"), ".current_dir(&folder).spawn()",
                        ".current_dir(&folder).stdout(Stdio::piped()).spawn()")
    jobs.write_text(replace_once(text, "Ok(_) => Ok(None),", CHILD), encoding="utf-8")
    cmd = ["cargo", "test", "--bin", "Universal-GPU-Unlock", "--locked", "--offline",
           "--no-run", "--message-format=json"]
    result = subprocess.run(cmd, cwd=crate, env=env, stdout=subprocess.PIPE, timeout=300)
    messages = [json.loads(line) for line in result.stdout.splitlines()]
    if result.returncode:
        for msg in messages:
            if msg.get("reason") == "compiler-message":
                print(msg["message"]["rendered"])
        result.check_returncode()
    return next(Path(m["executable"]) for m in messages if m.get("executable") and m["profile"]["test"])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("zip", type=Path)
    parser.add_argument("--expect-old-rejection", action="store_true", help=argparse.SUPPRESS)
    parser.add_argument("--from", dest="old", choices=OLD, default="3.0.4", help="the release that updates itself")
    args = parser.parse_args()
    package = args.zip.resolve(strict=True)
    tag = TAG
    if package.name != f"Universal_GPU_Unlock_{tag}.zip":
        raise ValueError("The published ZIP name must match the release tag")
    digest = hashlib.sha256(package.read_bytes()).hexdigest()
    if digest != Path(str(package) + ".sha256").read_text(encoding="ascii").split()[0].lower():
        raise ValueError("Sidecar digest mismatch")
    if not args.expect_old_rejection:
        with zipfile.ZipFile(package) as z:
            src = z.read("src/version.h")
            original = (ROOT / "src/version.h").read_bytes()
            # Compare logical lines for git archive checkouts with LF or CRLF.
            if src.splitlines() != original.splitlines() or f'"{tag}"'.encode() not in src:
                raise ValueError("Firmware header changed")
            if z.read("bin/version.h").splitlines() != original.splitlines():
                raise ValueError("Original header mismatch")
            for name in ("bin/BOOTX64.EFI", "bin/AdaUnlockDxe.efi"):
                data = z.read(name)
                if data != (ROOT / name).read_bytes() or tag.encode("ascii") not in data:
                    raise ValueError(f"{name} does not match the current release")
            binary = z.read(EXE)
            if binary != (ROOT / EXE).read_bytes() or b"--check-package" not in binary:
                raise ValueError("Expected the local application with offline package checks")
    with tempfile.TemporaryDirectory(prefix="gu-update-") as temp:
        base = Path(temp)
        work = base / "Windows Update ä"
        work.mkdir()
        target = work / EXE
        manifest = base / "release.json"
        url = f"https://github.com/BrightRaider/universal-gpu-unlock/releases/download/{tag}/{package.name}"
        manifest.write_text(json.dumps({"tag_name": tag, "assets": [{
            "name": package.name, "browser_download_url": url,
            "size": package.stat().st_size, "digest": "sha256:" + digest,
        }]}), encoding="utf-8")
        env = dict(os.environ, GU_RELEASE_JSON=str(manifest), GU_RELEASE_ZIP=str(package),
                   GU_ASSET_URL=url, LOCALAPPDATA=str(base / "local"), CARGO_TARGET_DIR=str(base / "target"))
        env.pop("GU_EXPECT_OLD_REJECTION", None)
        if args.expect_old_rejection:
            env["GU_EXPECT_OLD_REJECTION"] = "1"
        shutil.copyfile(build_runner(base, env, args.old), target)
        result = subprocess.run([target, "release::legacy_upgrade_local", "--exact", "--nocapture"],
                                cwd=work, env=env, stdout=subprocess.PIPE, timeout=300)
        print(result.stdout.decode("utf-8", errors="replace"))
        result.check_returncode()
        if b"1 passed" not in result.stdout:
            raise RuntimeError("The legacy test did not run")


if __name__ == "__main__":
    main()
