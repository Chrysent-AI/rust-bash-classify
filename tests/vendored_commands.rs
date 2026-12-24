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
        &["apt-get", "remove", "-s", "nginx"],
        &["apt-get", "--simulate", "purge", "nginx"],
        &["apt-get", "install", "--dry-run", "curl"],
        &["apt", "remove", "--dry-run", "nginx"],
        &["apt-get", "-s", "remove", "nginx"],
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

#[test]
fn podman_start_and_stop_are_development_and_deleting_is_dangerous() {
    let database = database();
    let readonly: &[&[&str]] = &[
        &["podman", "ps"],
        &["podman", "ps", "--format", "{{.ID}} {{.Command}}"],
        &["podman", "images"],
        &["podman", "inspect", "c"],
        &["podman", "logs", "--since", "24h", "c"],
        &["podman", "version"],
        &["podman", "container", "ls"],
        &["podman", "container", "inspect", "c"],
        &["podman", "image", "ls"],
        &["podman", "volume", "ls"],
        &["podman", "system", "df"],
        &["podman", "compose", "ps"],
        &["podman", "compose", "config"],
    ];
    for argv in readonly {
        assert_eq!(
            classify(&database, argv),
            Classification::Readonly,
            "{argv:?}"
        );
    }
    // Owner's rule: starting and stopping containers is development work.
    let external: &[&[&str]] = &[
        &["podman", "stop", "c"],
        &["podman", "start", "c"],
        &["podman", "restart", "c"],
        &["podman", "container", "stop", "c"],
        &["podman", "compose", "stop"],
        &["podman", "compose", "up", "-d"],
        &["podman", "create", "docker.io/multiarch/qemu-user-static"],
        &["podman", "cp", "c:/usr/bin/q", "/tmp/q"],
    ];
    for argv in external {
        assert_eq!(
            classify(&database, argv),
            Classification::ExternalEffects,
            "{argv:?}"
        );
    }
    let local: &[&[&str]] = &[
        &["podman", "build", "-t", "img", "."],
        &["podman", "pull", "img"],
        &["podman", "export", "c"],
        &["podman", "volume", "create", "v"],
    ];
    for argv in local {
        assert_eq!(
            classify(&database, argv),
            Classification::LocalEffects,
            "{argv:?}"
        );
    }
    // Adversarial: deleting or pruning is dangerous, through every spelling.
    let dangerous: &[&[&str]] = &[
        &["podman", "rm", "c"],
        &["podman", "rm", "-f", "c"],
        &["podman", "rmi", "img"],
        &["podman", "kill", "c"],
        &["podman", "container", "rm", "c"],
        &["podman", "container", "prune"],
        &["podman", "image", "rm", "img"],
        &["podman", "image", "prune"],
        &["podman", "volume", "rm", "v"],
        &["podman", "volume", "prune"],
        &["podman", "system", "prune", "-a"],
        &["podman", "system", "reset"],
        &["podman", "compose", "down"],
        &["podman", "rm", "--ignore", "c"],
        &["podman", "rm", "-t", "5", "c"],
        &["podman", "--context", "prod", "system", "prune"],
        &[
            "podman",
            "--remote",
            "--url",
            "tcp://prod:8080",
            "volume",
            "prune",
        ],
        &["podman", "--connection=prod", "rm", "-f", "c"],
        &["podman", "run", "--rm", "img"],
        &["podman", "exec", "-it", "c", "sh"],
        &["podman", "compose", "rm"],
    ];
    for argv in dangerous {
        assert_eq!(
            classify(&database, argv),
            Classification::Dangerous,
            "{argv:?}"
        );
    }
    // Undeclared verbs never read as harmless.
    for argv in [
        &["podman", "bogus"][..],
        &["podman", "volume", "bogus"],
        &["podman", "machine", "rm"],
    ] {
        assert_eq!(
            classify(&database, argv),
            Classification::Unknown,
            "{argv:?}"
        );
    }
}

#[test]
fn openssl_inspects_readonly_and_writes_key_material_locally() {
    let database = database();
    let readonly: &[&[&str]] = &[
        &["openssl", "version"],
        &["openssl", "x509", "-in", "c.pem", "-text", "-noout"],
        &["openssl", "verify", "-CAfile", "ca.pem", "c.pem"],
        &["openssl", "dgst", "-sha256", "file"],
        &["openssl", "sha256", "file"],
    ];
    for argv in readonly {
        assert_eq!(
            classify(&database, argv),
            Classification::Readonly,
            "{argv:?}"
        );
    }
    let local: &[&[&str]] = &[
        &["openssl", "genrsa", "-out", "key.pem", "2048"],
        &[
            "openssl", "req", "-x509", "-newkey", "rsa:2048", "-nodes", "-out", "c.pem",
        ],
        &["openssl", "rsa", "-in", "key.pem", "-check"],
        &["openssl", "pkey", "-in", "key.pem", "-text", "-noout"],
        &["openssl", "enc", "-aes-256-cbc", "-d", "-in", "file"],
    ];
    for argv in local {
        assert_eq!(
            classify(&database, argv),
            Classification::LocalEffects,
            "{argv:?}"
        );
    }
    assert_eq!(
        classify(&database, &["openssl", "s_client", "-connect", "host:443"]),
        Classification::ExternalEffects
    );
    assert_eq!(
        classify(&database, &["openssl", "bogus"]),
        Classification::Unknown
    );
}

#[test]
fn local_effect_tools_write_in_the_working_area_and_perf_never_hides_a_program() {
    let database = database();
    for argv in [
        &["mktemp", "/tmp/x-XXXXXX"][..],
        &["mktemp", "-d", "/tmp/d-XXXX"],
        &["objcopy", "-O", "binary", "a", "b"],
        &["strip", "bin"],
        &["rustfmt", "src/main.rs"],
        &["rustfmt", "--edition", "2021", "src/lib.rs"],
    ] {
        assert_eq!(
            classify(&database, argv),
            Classification::LocalEffects,
            "{argv:?}"
        );
    }
    for argv in [
        &["rustfmt", "--check", "src/main.rs"][..],
        &["rustfmt", "--version"],
    ] {
        assert_eq!(
            classify(&database, argv),
            Classification::Readonly,
            "{argv:?}"
        );
    }
    for argv in [
        &["perf", "report"][..],
        &["perf", "list"],
        &["perf", "annotate", "-i", "perf.data"],
    ] {
        assert_eq!(
            classify(&database, argv),
            Classification::Readonly,
            "{argv:?}"
        );
    }
    // Adversarial: a verb that runs another program stays UNKNOWN; it must
    // never classify as a harmless read that hides the program it runs.
    for argv in [
        &["perf", "stat", "--", "rm", "-rf", "/work/source"][..],
        &["perf", "record", "-g", "--", "./bench"],
        &["perf", "trace", "ls"],
        &["perf", "bogus"],
    ] {
        assert_eq!(
            classify(&database, argv),
            Classification::Unknown,
            "{argv:?}"
        );
    }
}

#[test]
fn opi_aliases_are_opi_and_bound_by_the_same_rules() {
    let database = database();
    for alias in ["opi-perf", "opi-beta"] {
        let readonly = format!("{alias} status");
        let locked = format!("{alias} lock git -- git status");
        for argv in [readonly.as_str(), locked.as_str()] {
            let words: Vec<&str> = argv.split(' ').collect();
            assert_eq!(
                classify(&database, &words),
                Classification::Readonly,
                "{alias}: {argv}"
            );
        }
        // Adversarial: the locked command keeps its verdict through the alias.
        let dangerous = format!("{alias} lock git -- {} --hard", "git reset");
        let words: Vec<&str> = dangerous.split(' ').collect();
        assert_eq!(
            classify(&database, &words),
            Classification::Dangerous,
            "{alias}"
        );
    }
}
