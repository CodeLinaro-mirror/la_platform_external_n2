use log::debug;

fn main() -> std::process::ExitCode {
    env_logger::init();

    #[cfg(target_os = "linux")]
    if log::log_enabled!(log::Level::Debug) {
        unsafe {
            let mut rlimits = libc::rlimit { rlim_cur: 0, rlim_max: 0 };
            if libc::getrlimit(libc::RLIMIT_CORE, &mut rlimits) != 0 {
                let errmsg = std::ffi::CStr::from_ptr(libc::strerror(*libc::__errno_location())).to_str().expect("failed to convert CStr to str");
                debug!("Failed to get rlimits: {}", errmsg);
            }
            debug!("Current RLIMIT_CORE: cur: {}, max: {}", rlimits.rlim_cur, rlimits.rlim_max);
            rlimits.rlim_cur = u64::max_value();
            rlimits.rlim_max = u64::max_value();
            if libc::setrlimit(libc::RLIMIT_CORE, &rlimits) != 0 {
                let errmsg = std::ffi::CStr::from_ptr(libc::strerror(*libc::__errno_location())).to_str().expect("failed to convert CStr to str");
                debug!("failed to set rlimits: {}", errmsg);
            } else {
                debug!("Set RLIMIT_CORE: cur: {}, max: {}", rlimits.rlim_cur, rlimits.rlim_max);
            }
        }
    }

    let exit_code = match n2::run::run() {
        Ok(code) => code,
        Err(err) => {
            println!("n2: error: {}", err);
            1
        }
    };
    debug!("Exiting from main with exit code {}", exit_code);
    exit_code.into()
}
