//! Tests for the 'validations' feature, which are build edges marked with |@.

use crate::e2e::*;

#[test]
fn basic_validation() -> anyhow::Result<()> {
    let space = TestSpace::new()?;
    space.write(
        "build.ninja",
        &[
            TOUCH_RULE,
            "build my_validation: touch",
            "build out: touch |@ my_validation",
            "",
        ]
        .join("\n"),
    )?;
    space.run_expect(&mut n2_command(vec!["out"]))?;
    assert!(space.read("out").is_ok());
    assert!(space.read("my_validation").is_ok());
    Ok(())
}

#[cfg(unix)]
#[test]
fn build_starts_before_validation_finishes() -> anyhow::Result<()> {
    // When a given target has a validation, that validation is part of the
    // overall build.  But despite there being a build edge, the target shouldn't
    // wait for the validation.
    // To verify this, we make the validation command internally wait for the
    // target, effectively reversing the dependency order at runtime.
    let space = TestSpace::new()?;
    space.write(
        "build.ninja",
        "
# Waits for the file $wait_for to exist, then touches $out.
rule build_slow
  command = until [ -f $wait_for ]; do sleep 0.1; done; touch $out

rule build_fast
  command = touch $out

build out: build_fast regular_input |@ validation_input
build regular_input: build_fast
build validation_input: build_slow
  wait_for = out
",
    )?;
    space.run_expect(&mut n2_command(vec!["out"]))?;
    Ok(())
}

#[cfg(unix)]
#[test]
fn build_fails_when_validation_fails() -> anyhow::Result<()> {
    use anyhow::bail;

    let space = TestSpace::new()?;
    space.write(
        "build.ninja",
        "
rule touch
  command = touch $out

rule fail
  command = exit 1

build out: touch |@ validation_input
build validation_input: fail
",
    )?;
    // TODO(b/318434287): Remove logging after debugging issue
    let mut cmd = n2_command(vec!["out"]);
    cmd.current_dir(space.path());
    cmd.env("RUST_LOG", "debug");
    eprintln!("About to run n2 during build_fails_when_validation_fails");
    let mut child = cmd.spawn()?;
    std::thread::sleep(std::time::Duration::from_secs(5));
    if let Some(status) = child.try_wait()? {
        eprintln!("Finished running n2 during build_fails_when_validation_fails");
        assert!(!status.success());
    } else {
        // it's hung, kill it with SIGSEGV and collect its core dump
        eprintln!("Sending SIGSEGV to n2, id: {}", child.id().to_string());
        assert!(std::process::Command::new("kill")
            .args(["-11", &child.id().to_string()])
            .status()?.success());
        std::thread::sleep(std::time::Duration::from_secs(1));
        if let Some(_) = child.try_wait()? {
            eprintln!("n2 exited after the SIGSEGV");
        } else {
            // for some reason it seems to take 2 SIGSEGVs to kill it
            eprintln!("n2 did not exit after the SIGSEGV, trying again");
            assert!(std::process::Command::new("kill")
                .args(["-11", &child.id().to_string()])
                .status()?.success());
            std::thread::sleep(std::time::Duration::from_secs(1));
            if let Some(_) = child.try_wait()? {
                eprintln!("n2 exited after the 2nd SIGSEGV");
            } else {
                eprintln!("n2 did not exit after the 2nd SIGSEGV");
            }
        }
        let dist_dir = std::env::var("DIST_DIR")?;
        let dist_dir = std::path::Path::new(&dist_dir);
        let mut found = false;
        for entry in std::fs::read_dir(space.path())? {
            let entry = entry?;
            let file_name = entry.file_name().into_string().unwrap();
            eprintln!("File in test dir: {}", file_name);
            if file_name.starts_with("core") {
                let dst = dist_dir.join(entry.file_name());
                eprintln!("Copying core dump file from {} to {}", entry.path().display(), dst.display());
                std::fs::copy(entry.path(), dst)?;
                found = true;
            }
        }
        std::fs::copy(n2_binary(), dist_dir.join("n2"))?;
        if !found {
            eprintln!("No core dump found");
        }
        bail!("n2 hung forever, check for core dump");
    }

    Ok(())
}

#[test]
fn validation_inputs_break_cycles() -> anyhow::Result<()> {
    let space = TestSpace::new()?;
    space.write(
        "build.ninja",
        &[
            TOUCH_RULE,
            "build out: touch |@ validation_input",
            "build validation_input: touch out",
            "",
        ]
        .join("\n"),
    )?;
    space.run_expect(&mut n2_command(vec!["out"]))?;
    Ok(())
}
