use super::{BucketCommands, Cli, Commands};
use clap::Parser;

#[test]
fn parses_bucket_create_command() {
    let cli = Cli::try_parse_from(["my-mini-fs", "bucket", "create", "demo-bucket"])
        .expect("bucket create command should parse");

    match cli.command {
        Commands::Bucket {
            command: BucketCommands::Create { bucket },
        } => assert_eq!("demo-bucket", bucket),
        _ => panic!("expected bucket create command"),
    }
}

#[test]
fn parses_bucket_use_command() {
    let cli = Cli::try_parse_from(["my-mini-fs", "bucket", "use", "photos"])
        .expect("bucket use command should parse");

    match cli.command {
        Commands::Bucket {
            command: BucketCommands::Use { bucket },
        } => assert_eq!("photos", bucket),
        _ => panic!("expected bucket use command"),
    }
}

#[test]
fn parses_bucket_current_command() {
    let cli = Cli::try_parse_from(["my-mini-fs", "bucket", "current"])
        .expect("bucket current command should parse");

    match cli.command {
        Commands::Bucket {
            command: BucketCommands::Current,
        } => {}
        _ => panic!("expected bucket current command"),
    }
}

#[test]
fn parses_list_prefix_argument() {
    let cli =
        Cli::try_parse_from(["my-mini-fs", "list", "docs/"]).expect("list prefix should parse");

    match cli.command {
        Commands::List { prefix } => assert_eq!(Some("docs/".to_string()), prefix),
        _ => panic!("expected list command with prefix"),
    }
}

#[test]
fn parses_upload_without_object_name() {
    let cli = Cli::try_parse_from(["my-mini-fs", "upload", "/tmp/hello.txt"])
        .expect("upload without object name should parse");

    match cli.command {
        Commands::Upload {
            local_path,
            object_name,
        } => {
            assert_eq!("/tmp/hello.txt", local_path);
            assert_eq!(None, object_name);
        }
        _ => panic!("expected upload command"),
    }
}

#[test]
fn parses_stat_command() {
    let cli = Cli::try_parse_from(["my-mini-fs", "stat", "hello.txt"])
        .expect("stat command should parse");

    match cli.command {
        Commands::Stat { object_name } => assert_eq!("hello.txt", object_name),
        _ => panic!("expected stat command"),
    }
}

#[test]
fn parses_copy_command() {
    let cli = Cli::try_parse_from(["my-mini-fs", "cp", "hello.txt", "hello-copy.txt"])
        .expect("copy command should parse");

    match cli.command {
        Commands::Copy {
            source_key,
            dest_key,
        } => {
            assert_eq!("hello.txt", source_key);
            assert_eq!("hello-copy.txt", dest_key);
        }
        _ => panic!("expected copy command"),
    }
}

#[test]
fn parses_move_command() {
    let cli = Cli::try_parse_from(["my-mini-fs", "mv", "hello.txt", "moved/hello.txt"])
        .expect("move command should parse");

    match cli.command {
        Commands::Move {
            source_key,
            dest_key,
        } => {
            assert_eq!("hello.txt", source_key);
            assert_eq!("moved/hello.txt", dest_key);
        }
        _ => panic!("expected move command"),
    }
}

#[test]
fn parses_sync_command() {
    let cli = Cli::try_parse_from(["my-mini-fs", "sync", "./local", "backup"])
        .expect("sync command should parse");

    match cli.command {
        Commands::Sync { local_dir, prefix } => {
            assert_eq!("./local", local_dir);
            assert_eq!("backup", prefix);
        }
        _ => panic!("expected sync command"),
    }
}

#[test]
fn parses_gui_command_with_defaults() {
    let cli = Cli::try_parse_from(["my-mini-fs", "gui"]).expect("gui command should parse");

    match cli.command {
        Commands::Gui { host, port } => {
            assert_eq!("127.0.0.1", host);
            assert_eq!(8080, port);
        }
        _ => panic!("expected gui command"),
    }
}

#[test]
fn parses_gui_command_with_host_and_port() {
    let cli = Cli::try_parse_from(["my-mini-fs", "gui", "--host", "0.0.0.0", "--port", "18080"])
        .expect("gui command should parse");

    match cli.command {
        Commands::Gui { host, port } => {
            assert_eq!("0.0.0.0", host);
            assert_eq!(18080, port);
        }
        _ => panic!("expected gui command"),
    }
}
