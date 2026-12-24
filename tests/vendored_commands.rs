// SPDX-FileCopyrightText: 2026 Chrysent LLC
// SPDX-License-Identifier: MIT
//! Regression coverage for locally maintained definitions under
//! `vendor/commands/`. Every verdict change is pinned here together with the
//! adversarial spellings that must not become more permissive.

use bash_classify::models::CommandInvocation;
use bash_classify::{match_command, Classification, CommandDatabase};

fn classify(database: &CommandDatabase, argv: &[&str]) -> Classification {
    let invocation = CommandInvocation {
        argv: argv.iter().map(|a| (*a).to_owned()).collect(),
        redirects: vec![],
        position_in_pipeline: 0,
        pipeline_length: 1,
        context: "toplevel".to_owned(),
        operator_before: None,
        is_background: false,
    };
    match_command(&invocation, database).unwrap().classification
}

fn database() -> CommandDatabase {
    CommandDatabase::new(None, None).unwrap()
}

#[test]
fn date_display_options_are_readonly_and_setting_the_clock_stays_dangerous() {
    let database = database();
    // The former definition declared only -s/--set under strict: true, so
    // every display option escalated to UNKNOWN.
    let readonly: &[&[&str]] = &[
        &["date"],
        &["date", "-u"],
        &["date", "-u", "+%Y-%m-%dT%H:%M:%SZ"],
        &["date", "--iso-8601=seconds"],
        &["date", "-Iseconds"],
        &["date", "-r", "file"],
        &["date", "-d", "yesterday"],
        &["date", "+%s"],
    ];
    for argv in readonly {
        assert_eq!(
            classify(&database, argv),
            Classification::Readonly,
            "{argv:?}"
        );
    }
    // The definition stays strict: an option it does not know is still UNKNOWN.
    for argv in [
        &["date", "-Z"][..],
        &["date", "--bogus"],
        &["date", "-u", "-Z"],
    ] {
        assert_eq!(
            classify(&database, argv),
            Classification::Unknown,
            "{argv:?}"
        );
    }
    // Adversarial: setting the clock must not become more permissive, through
    // either spelling, with the value attached or separate, with or without -u.
    let dangerous: &[&[&str]] = &[
        &["date", "-s", "2020-01-01"],
        &["date", "--set", "2020-01-01"],
        &["date", "--set=2020-01-01"],
        &["date", "-u", "-s", "2020-01-01"],
        &["date", "-s2020-01-01"],
    ];
    for argv in dangerous {
        assert_eq!(
            classify(&database, argv),
            Classification::Dangerous,
            "{argv:?}"
        );
    }
}

#[test]
fn readonly_development_tools_are_reads() {
    let database = database();
    let cases: &[&[&str]] = &[
        &["pgrep", "-af", "sampler.py"],
        &["pgrep", "-f", "x"],
        &["pgrep", "-c", "x"],
        &["cmp", "a", "b"],
        &["readelf", "-h", "bin"],
        &["nproc"],
        &["od", "-c", "file"],
        &["nm", "bin"],
        &["objdump", "-d", "bin"],
        &["base64", "file"],
        &["base64", "-d", "file"],
        &["man", "bash"],
        &["col", "-b"],
        &["bc"],
        &["xxd", "file"],
        &["shasum", "-a", "256", "file"],
        &["gitleaks", "detect", "--no-git"],
        &["gitleaks", "git", "-n"],
        &["command-guard", "validate", "--policy", "p.toml"],
        &["dpkg-query", "-W", "-f", "${Version}", "pkg"],
    ];
    for argv in cases {
        assert_eq!(
            classify(&database, argv),
            Classification::Readonly,
            "{argv:?}"
        );
    }
}

#[test]
fn shell_builtins_change_shell_state_only() {
    let database = database();
    let cases: &[&[&str]] = &[
        &["set", "-euo", "pipefail"],
        &["set", "--", "a", "b"],
        &["shift", "2"],
        &["shift"],
        &["return", "1"],
        &["continue"],
        &["break"],
        &["exit", "1"],
        &["umask", "022"],
    ];
    for argv in cases {
        assert_eq!(
            classify(&database, argv),
            Classification::Readonly,
            "{argv:?}"
        );
    }
}

#[test]
fn rustc_compiles_locally_and_answers_questions_readonly() {
    let database = database();
    let readonly: &[&[&str]] = &[
        &["rustc", "--version"],
        &["rustc", "-V"],
        &["rustc", "-vV"],
        &["rustc", "--print", "cfg"],
    ];
    for argv in readonly {
        assert_eq!(
            classify(&database, argv),
            Classification::Readonly,
            "{argv:?}"
        );
    }
    let local: &[&[&str]] = &[
        &["rustc", "main.rs"],
        &["rustc", "--edition", "2021", "main.rs"],
    ];
    for argv in local {
        assert_eq!(
            classify(&database, argv),
            Classification::LocalEffects,
            "{argv:?}"
        );
    }
}

#[test]
fn dpkg_and_apt_get_query_readonly_and_mutate_dangerously() {
    let database = database();
    let readonly: &[&[&str]] = &[
        &["dpkg", "-l"],
        &["dpkg", "-L", "pkg"],
        &["dpkg", "-s", "pkg"],
        &["apt-get", "policy", "pkg"],
        &["apt-get", "show", "pkg"],
        &["apt-get", "search", "pkg"],
    ];
    for argv in readonly {
        assert_eq!(
            classify(&database, argv),
            Classification::Readonly,
            "{argv:?}"
        );
    }
    let external: &[&[&str]] = &[&["apt-get", "update"]];
    for argv in external {
        assert_eq!(
            classify(&database, argv),
            Classification::ExternalEffects,
            "{argv:?}"
        );
    }
    let dangerous: &[&[&str]] = &[
        &["dpkg", "-i", "pkg.deb"],
        &["dpkg", "--install", "pkg.deb"],
        &["dpkg", "-r", "pkg"],
        &["dpkg", "--remove", "pkg"],
        &["dpkg", "-P", "pkg"],
        &["dpkg", "--purge", "pkg"],
        &["dpkg", "--configure", "pkg"],
        &["apt-get", "install", "pkg"],
        &["apt-get", "remove", "pkg"],
        &["apt-get", "purge", "pkg"],
        &["apt-get", "upgrade"],
        &["apt-get", "autoremove"],
    ];
    for argv in dangerous {
        assert_eq!(
            classify(&database, argv),
            Classification::Dangerous,
            "{argv:?}"
        );
    }
}

#[test]
fn tailscale_inspects_readonly_and_connects_externally() {
    let database = database();
    let readonly: &[&[&str]] = &[
        &["tailscale", "status"],
        &["tailscale", "ping", "--tsmp", "-c", "1", "host"],
        &["tailscale", "ip"],
        &["tailscale", "dns", "status"],
    ];
    for argv in readonly {
        assert_eq!(
            classify(&database, argv),
            Classification::Readonly,
            "{argv:?}"
        );
    }
    let external: &[&[&str]] = &[
        &["tailscale", "up"],
        &["tailscale", "down"],
        &["tailscale", "logout"],
    ];
    for argv in external {
        assert_eq!(
            classify(&database, argv),
            Classification::ExternalEffects,
            "{argv:?}"
        );
    }
    assert_eq!(
        classify(&database, &["tailscale", "ssh", "host", "uptime"]),
        Classification::Dangerous
    );
    // Undeclared dns mutations stay unknown rather than borrowing the read.
    assert_eq!(
        classify(
            &database,
            &["tailscale", "dns", "add", "nameserver", "1.1.1.1"]
        ),
        Classification::Unknown
    );
}

#[test]
fn opi_is_allowed_and_the_command_it_locks_decides() {
    let database = database();
    let readonly: &[&[&str]] = &[
        &["opi", "status"],
        &["opi", "ticket", "list"],
        &["opi", "ticket", "update", "BUG-1", "--status", "open"],
        &[
            "opi",
            "checkpoint",
            "update",
            "--ticket",
            "X",
            "--log",
            "done",
        ],
        &[
            "opi",
            "lock",
            "git",
            "--timeout",
            "600",
            "--",
            "git",
            "status",
        ],
        &["opi", "lock", "git", "--", "git", "worktree", "list"],
        &["opi", "run"],
        &["opi", "headless"],
    ];
    for argv in readonly {
        assert_eq!(
            classify(&database, argv),
            Classification::Readonly,
            "{argv:?}"
        );
    }
    // Adversarial: the locked command keeps its own verdict.
    let dangerous: &[&[&str]] = &[
        &["opi", "lock", "git", "--", "git", "reset", "--hard"],
        &[
            "opi",
            "lock",
            "git",
            "--timeout",
            "60",
            "--",
            "git",
            "clean",
            "-fdx",
        ],
        &["opi", "lock", "git", "--", "rm", "-rf", "/work/source"],
    ];
    for argv in dangerous {
        assert_eq!(
            classify(&database, argv),
            Classification::Dangerous,
            "{argv:?}"
        );
    }
    // A locked command the database does not know is unknown, not allowed
    // through opi.
    assert_eq!(
        classify(&database, &["opi", "lock", "git", "--", "bogus-tool", "x"]),
        Classification::Unknown
    );
}
