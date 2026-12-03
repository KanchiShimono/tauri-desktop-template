use domain::assignee::AssigneeName;

use super::BlankSearch;
use super::NameSearchKey;

#[test]
fn registered_names_and_queries_produce_the_same_idempotent_key() {
    let cases: &[(&str, &[&str])] = &[
        ("山田太郎", &["山田　太郎", "山田 太郎", "山田太郎"]),
        (
            "すすき",
            &["すずき", "ｽｽﾞｷ", "ススキ", "すす\u{3099}き", "すす゛き"],
        ),
        ("はは", &["ぱぱ", "ﾊﾟﾊﾟ", "はは", "は゜は゜"]),
        ("葛西", &["葛\u{e0100}西", "葛西"]),
        ("神田", &["神田", "神\u{fe00}田", "神田"]),
        ("alice", &["Ａｌｉｃｅ", "ALICE"]),
        ("jose", &["José", "Jose\u{0301}", "JOSE"]),
        ("son", &["Sơn", "So\u{031b}n", "SON"]),
        ("\u{a7cf}", &["\u{a7ce}", "\u{a7cf}"]),
        ("strasse", &["Straße", "STRASSE"]),
        ("o'connor", &["O’Connor", "O'Connor"]),
        ("jean-luc", &["Jean‑Luc", "Jean‐Luc", "Jean-Luc"]),
        ("mary ann", &["Mary\u{00a0}  Ann", "Mary Ann"]),
        ("山田 alice", &["山田　Ａｌｉｃｅ", "山田 Alice"]),
        ("しょん・すみす", &["ｼﾞｮﾝ･ｽﾐｽ", "ジョン・スミス"]),
        ("ゝ", &["ヽ", "ヾ"]),
        ("しょーし", &["ジョージ", "ジョ ー ジ"]),
    ];
    for &(expected, spellings) in cases {
        for &spelling in spellings {
            let name: AssigneeName = spelling.parse().expect("valid name");
            let key: NameSearchKey = spelling.parse().expect("nonblank query");
            assert_eq!(key.as_ref(), expected, "{spelling}");
            assert_eq!(NameSearchKey::from(&name), key);
            assert_eq!(key.as_ref().parse(), Ok(key));
        }
    }
}

#[test]
fn standalone_marks_emoji_and_marks_of_other_scripts_are_preserved() {
    for text in [
        "\u{0301}",
        "\u{3099}",
        "👩‍💻",
        "✈️",
        "✈︎",
        "कुमार",
        "a\u{3099}",
        "a\u{0650}",
        "a\u{fe00}",
        "葛\u{fe0f}",
        "\u{feff}",
    ] {
        let key: NameSearchKey = text.parse().expect("nonblank query");
        assert_eq!(key.as_ref(), text);
    }
}

#[test]
fn whitespace_only_search_is_blank_and_outer_whitespace_is_ignored() {
    for text in ["", "  ", "\u{00a0}　\t\n\u{0085}"] {
        assert_eq!(text.parse::<NameSearchKey>(), Err(BlankSearch));
    }
    assert_eq!(
        "\n\u{3000}Mary\t\u{00a0} Ann  ".parse::<NameSearchKey>(),
        "Mary Ann".parse::<NameSearchKey>(),
    );
}

#[test]
fn distinct_spellings_do_not_match_after_normalization() {
    for (registered, query) in [
        ("山田　太郎", "やまだたろう"),
        ("山田　太郎", "yamada"),
        ("髙橋", "高橋"),
        ("佐々木", "佐佐木"),
        ("きょう", "きよう"),
        ("ジョージ", "ジョジ"),
        ("ジョン・スミス", "ジョンスミス"),
        ("Ann A", "Anna"),
        ("O’Connor", "OConnor"),
        ("Søren", "Soren"),
        ("A_100%", "a-1"),
    ] {
        let name: AssigneeName = registered.parse().expect("valid name");
        let key = NameSearchKey::from(&name);
        let term: NameSearchKey = query.parse().expect("nonblank query");
        assert!(
            !key.as_ref().contains(term.as_ref()),
            "{registered} matched {query}"
        );
    }
}
