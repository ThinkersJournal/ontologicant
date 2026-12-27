// SPDX-License-Identifier: MIT OR Apache-2.0
#![allow(missing_docs)]
//! README, loading from a directory: a file listed in `pack.toml` but absent from the directory is refused, `sha256` is the
//! lowercase hex SHA-256 of the file's bytes, 64 characters, and `lang`, `url` and `retrieved` are optional.
use ontologicant_pack::{LoadError, PackError, open_graph};
use semanticant_pack::sha256_hex;

fn manifest(name: &str, file: &str, sha: &str) -> String {
    format!(
        "schema = 1\nname = \"{name}\"\nversion = \"0.1.0\"\nkind = \"graph\"\n\n[provenance]\nsource = \"s\"\nlicence = \"MIT\"\ncredit = \"c\"\n\n[[files]]\nname = \"{file}\"\nsha256 = \"{sha}\"\n"
    )
}

#[test]
fn a_file_the_manifest_lists_but_the_directory_lacks_is_refused() {
    let body = "ontologicant-graph 1\n";
    let dir = std::env::temp_dir().join(format!(
        "ontologicant-claims-missing-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("pack.toml"),
        manifest("m", "g.txt", &sha256_hex(body.as_bytes())),
    )
    .unwrap();
    if std::env::var("KEEP_LISTED_FILE").is_ok() {
        std::fs::write(dir.join("g.txt"), body).unwrap();
    }
    let got = open_graph(&dir, "g.txt");
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(
        matches!(got, Err(LoadError::Pack(PackError::Missing(ref n))) if n == "g.txt"),
        "expected Pack(Missing(\"g.txt\"))"
    );
}

#[test]
fn sha256_hex_is_lowercase_hex_of_64_characters_and_is_the_sha256_of_the_bytes() {
    let h = sha256_hex(b"abc");
    assert_eq!(h.len(), 64);
    assert!(
        h.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    );
    assert_eq!(
        h,
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_ne!(sha256_hex(b"abd"), h);
}

/// A graph pack with the optional manifest fields present or absent. `RETRIEVED_VALUE` replaces the date (a test hook).
fn opens(tag: &str, lang: bool, url: bool, retrieved: bool) -> bool {
    let body = ontologicant_graph::Graph::new().to_text();
    let dir = std::env::temp_dir().join(format!(
        "ontologicant-claims-opt-{tag}-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let date = std::env::var("RETRIEVED_VALUE").unwrap_or_else(|_| "2026-12-27".into());
    let mut m = String::from("schema = 1\nname = \"m\"\nversion = \"0.1.0\"\nkind = \"graph\"\n");
    if lang {
        m.push_str("lang = \"en\"\n");
    }
    m.push_str("\n[provenance]\nsource = \"s\"\nlicence = \"MIT\"\ncredit = \"c\"\n");
    if url {
        m.push_str("url = \"https://example.org/data\"\n");
    }
    if retrieved {
        m.push_str(&format!("retrieved = \"{date}\"\n"));
    }
    m.push_str(&format!(
        "\n[[files]]\nname = \"g.txt\"\nsha256 = \"{}\"\n",
        sha256_hex(body.as_bytes())
    ));
    std::fs::write(dir.join("pack.toml"), m).unwrap();
    std::fs::write(dir.join("g.txt"), &body).unwrap();
    let got = open_graph(&dir, "g.txt");
    std::fs::remove_dir_all(&dir).unwrap();
    got.is_ok()
}

#[test]
fn lang_url_and_retrieved_are_optional_each_alone_and_together() {
    assert!(opens("none", false, false, false), "none of the three");
    assert!(opens("lang", true, false, false), "lang only");
    assert!(opens("url", false, true, false), "url only");
    assert!(opens("retrieved", false, false, true), "retrieved only");
    assert!(opens("all", true, true, true), "all three");
}
