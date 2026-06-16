use std::path::PathBuf;

fn main() {
    let mut args = std::env::args_os().skip(1).collect::<Vec<_>>();
    let Some(command) = args
        .first()
        .map(|value| value.to_string_lossy().to_string())
    else {
        print_usage_and_exit();
    };
    args.remove(0);

    let result = match command.as_str() {
        "check" => check(args),
        "merge" => merge(args),
        _ => {
            print_usage_and_exit();
        }
    };

    if let Err(error) = result {
        eprintln!("{error}");
        std::process::exit(1);
    }
}

fn check(args: Vec<std::ffi::OsString>) -> Result<(), String> {
    let Some(input) = args.first().map(PathBuf::from) else {
        return Err("usage: a2l_ops check <input.a2l>".to_string());
    };
    let content = std::fs::read_to_string(&input)
        .map_err(|error| format!("failed to read {}: {error}", input.display()))?;
    let messages = a2ltool::check_string(&content, false)?;
    println!("input={}", input.display());
    println!("check_messages={}", messages.len());
    for message in messages {
        println!("  {message}");
    }
    Ok(())
}

fn merge(args: Vec<std::ffi::OsString>) -> Result<(), String> {
    if args.len() < 3 {
        return Err("usage: a2l_ops merge <a.a2l> <b.a2l> <out.a2l> [--overwrite]".to_string());
    }
    let a_path = PathBuf::from(&args[0]);
    let b_path = PathBuf::from(&args[1]);
    let out_path = PathBuf::from(&args[2]);
    let overwrite = args
        .iter()
        .skip(3)
        .any(|arg| arg.to_string_lossy() == "--overwrite");

    let a_content = std::fs::read_to_string(&a_path)
        .map_err(|error| format!("failed to read {}: {error}", a_path.display()))?;
    let b_content = std::fs::read_to_string(&b_path)
        .map_err(|error| format!("failed to read {}: {error}", b_path.display()))?;
    let merged = a2ltool::merge_strings(&a_content, &b_content, overwrite)?;
    let messages = a2ltool::check_string(&merged, false)?;
    std::fs::write(&out_path, merged)
        .map_err(|error| format!("failed to write {}: {error}", out_path.display()))?;

    println!("a={}", a_path.display());
    println!("b={}", b_path.display());
    println!("output={}", out_path.display());
    println!("overwrite={overwrite}");
    println!("check_messages={}", messages.len());
    for message in messages.iter().take(20) {
        println!("  {message}");
    }
    Ok(())
}

fn print_usage_and_exit() -> ! {
    eprintln!("usage:");
    eprintln!("  a2l_ops check <input.a2l>");
    eprintln!("  a2l_ops merge <a.a2l> <b.a2l> <out.a2l> [--overwrite]");
    std::process::exit(2);
}
