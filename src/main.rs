use log::debug;

fn main() {
    env_logger::init();
    let exit_code = match n2::run::run() {
        Ok(code) => code,
        Err(err) => {
            println!("n2: error: {}", err);
            1
        }
    };
    debug!("Exiting from main with exit code {}", exit_code);
    if exit_code != 0 {
        std::process::exit(exit_code);
    }
}
