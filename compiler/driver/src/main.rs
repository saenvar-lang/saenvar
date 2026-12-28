fn main() {
    let code = saenvar_driver::run(std::env::args_os().skip(1));
    std::process::exit(code);
}
