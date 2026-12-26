//! `concord -t -c <file>`: loads a profile without running it and prints, as JSON, what applying
//! it would warn about. Exits 0 when it loads and 1 when it does not, as mihomo's `-t`.

use std::process::ExitCode;

use serde_json::json;

#[derive(Debug, PartialEq)]
pub struct Options {
    pub config: String,
    pub android: bool,
    pub document: bool,
}

pub async fn run(options: Options) -> ExitCode {
    use concord_engine::ops::{LoadContext, check_config, check_document};
    let scope = concord_platform::CallerScope::Standalone;
    let context = LoadContext {
        home: None,
        platform: if options.android {
            concord_engine::Platform::Android
        } else {
            concord_engine::Platform::TARGET
        },
        mitm: None,
    };
    let checked = match options.document {
        true => check_document(scope, options.config, context)
            .await
            .map(|checked| {
                let (warnings, document) = (checked.warnings, checked.document);
                json!({ "warnings": warnings, "document": document, "digest": checked.digest })
            }),
        false => (check_config(scope, options.config, context).await)
            .map(|warnings| json!({ "warnings": warnings })),
    };
    match checked {
        Ok(printed) => {
            println!("{printed}");
            ExitCode::SUCCESS
        }
        Err(failure) => {
            println!("{}", json!({ "error": failure.to_string() }));
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standalone::{Command, parse};

    fn args(list: &[&str]) -> Vec<String> {
        std::iter::once("-t".to_owned())
            .chain(list.iter().map(ToString::to_string))
            .collect()
    }

    #[test]
    fn a_check_needs_a_profile() {
        assert_eq!(
            parse(args(&["-c", "a.yaml", "--android"])),
            Ok(Command::Check(Options {
                config: "a.yaml".into(),
                android: true,
                document: false,
            }))
        );
        assert!(matches!(
            parse(args(&["-c", "a.yaml", "--document"])),
            Ok(Command::Check(Options { document: true, .. }))
        ));
        assert!(parse(args(&[])).is_err());
        assert!(parse(args(&["-c"])).is_err());
        assert!(parse(args(&["-x"])).is_err());
    }
}
