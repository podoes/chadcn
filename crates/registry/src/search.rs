//! Which component answers a need said in plain words.
//!
//! Plain ranking over the descriptions: a rare word counts more than a common one, a name
//! or a "use when" line more than other prose, and a "use instead" line counts for the
//! component it points to, not for the one that says it.

use std::collections::{BTreeMap, BTreeSet};

use crate::{Description, catalog};

/// How much finding a word somewhere says about a component.
const NAME: f64 = 8.0;
const TYPE: f64 = 5.0;
const WHEN: f64 = 4.0;
const PURPOSE: f64 = 3.0;
const METHOD: f64 = 1.5;
const EXAMPLE: f64 = 1.0;
/// A word that only means the same is weaker than the word itself.
const SYNONYM: f64 = 0.7;

/// Words that mean the same when someone says what they need.
const SYNONYMS: &[&[&str]] = &[
    &["pick", "choose", "choice", "single", "option", "radio"],
    &["confirm", "sure", "question", "answer"],
    &["delete", "destroy", "remove", "destructive", "danger"],
    &["secret", "password", "credential", "token", "passphrase"],
    &["empty", "nothing", "none"],
    &["status", "state", "health", "failed", "running"],
    &[
        "notify",
        "notification",
        "toast",
        "message",
        "tell",
        "saved",
        "transient",
        "happened",
        "success",
        "alert",
    ],
    &["more", "actions", "menu", "overflow", "kebab"],
    &["toggle", "switch", "on", "off", "enable"],
    &["yes", "no", "checkbox", "agree", "accept", "consent"],
    &["list", "rows", "table", "records", "compare"],
    &["navigation", "navigate", "section", "tabs"],
    &["hint", "explain", "tooltip", "hover"],
    &["multiline", "paragraph", "description", "textarea"],
    &["loading", "busy", "spinner", "saving", "progress"],
    &["group", "box", "panel", "card"],
];

/// What people call a thing, and what it is called here: as good as the word itself.
const ALIASES: &[(&str, &str)] = &[
    ("dropdown", "select"),
    ("popup", "dialog"),
    ("modal", "dialog"),
    ("overlay", "dialog"),
    ("confirm", "dialog"),
    ("sure", "confirm"),
    ("warn", "dialog"),
    ("notification", "toast"),
    ("banner", "notice"),
    ("status", "badge"),
    ("autocomplete", "combobox"),
    ("typeahead", "combobox"),
    ("searchable", "combobox"),
    ("unsaved", "save_bar"),
    ("sortable", "sort"),
    ("several", "multi"),
    ("multiple", "multi"),
];

const STOPWORDS: &[&str] = &[
    "a",
    "an",
    "the",
    "of",
    "to",
    "for",
    "in",
    "or",
    "and",
    "with",
    "is",
    "are",
    "it",
    "that",
    "this",
    "something",
    "someone",
    "thing",
    "my",
    "i",
    "some",
    "user",
    "show",
    "how",
    "do",
    "can",
    "when",
    "be",
    "you",
    "one",
    "two",
    "three",
    "from",
    "at",
    "as",
    "what",
    "before",
    "after",
    "while",
    "us",
];

/// Lower case and without the commonest endings, so that "deleting" meets "deletion".
fn stem(word: &str) -> String {
    let mut word = word.to_lowercase();
    for ending in ["ation", "ion", "ing", "ed", "es", "s"] {
        if let Some(rest) = word.strip_suffix(ending)
            && rest.len() >= 3
        {
            word.truncate(rest.len());
            break;
        }
    }
    if word.len() > 3 && word.ends_with('e') {
        word.pop();
    }
    word
}

fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty() && !STOPWORDS.contains(&w.to_lowercase().as_str()))
}

/// The words of a type or component name: `IconButton` is "icon" and "button".
fn split_name(name: &str) -> String {
    let mut out = String::with_capacity(name.len() + 4);
    for c in name.chars() {
        if c.is_uppercase() {
            out.push(' ');
        }
        out.push(if c == '_' { ' ' } else { c });
    }
    out
}

/// The strongest place each word of a component is found.
#[derive(Default)]
struct Index(BTreeMap<String, f64>);

impl Index {
    fn add(&mut self, weight: f64, text: &str) {
        for word in words(text) {
            let known = self.0.entry(stem(word)).or_default();
            *known = known.max(weight);
        }
    }
}

/// The string literals a person would read in an example.
pub(crate) fn texts(example: &str) -> impl Iterator<Item = &str> {
    example
        .lines()
        .filter(|line| !line.trim_start().starts_with("assert"))
        .flat_map(|line| line.split('"').skip(1).step_by(2))
        .filter(|text| text.contains(|c: char| c == ' ' || c.is_uppercase()))
}

fn index(all: &[Description]) -> Vec<Index> {
    let mut found: Vec<Index> = all.iter().map(|_| Index::default()).collect();
    for (at, d) in all.iter().enumerate() {
        let own = &mut found[at];
        // What kind of thing it is says less than which: `data_table` is one of the tables.
        let (which, kind) = d.name.rsplit_once('_').unwrap_or((d.name, ""));
        own.add(NAME, &split_name(which));
        own.add(TYPE, kind);
        own.add(PURPOSE, &d.purpose);
        for line in &d.use_when {
            own.add(WHEN, line);
        }
        for ty in &d.types {
            own.add(TYPE, &split_name(&ty.name));
            own.add(PURPOSE, &ty.doc);
            for property in &ty.properties {
                own.add(METHOD, &property.name);
            }
        }
        // The module's doc tests and the states of the gallery.
        let states = catalog::component(d.name).map_or("", |c| c.examples);
        for example in d.examples.iter().map(String::as_str).chain([states]) {
            for text in texts(example) {
                own.add(EXAMPLE, text);
            }
        }
    }
    // "A value in a form: use `RadioCards`." is about `RadioCards`.
    let owner: BTreeMap<&str, usize> = all
        .iter()
        .enumerate()
        .flat_map(|(at, d)| d.types.iter().map(move |t| (t.name.as_str(), at)))
        .collect();
    for d in all {
        for line in &d.use_instead {
            let Some((need, instead)) = line.split_once(':') else {
                continue;
            };
            for name in instead.split('`').skip(1).step_by(2) {
                if let Some(&at) = owner.get(name) {
                    found[at].add(WHEN, need);
                }
            }
        }
    }
    found
}

/// How many words of `need` are in `text`.
pub(crate) fn shared(need: &str, text: &str) -> usize {
    let spelled = split_name(text);
    let there: BTreeSet<String> = words(&spelled).map(stem).collect();
    let wanted: BTreeSet<String> = words(need).map(stem).collect();
    wanted.intersection(&there).count()
}

/// The components of `all` that fit `need`, such as "pick one option", best first.
#[must_use]
pub fn search<'a>(need: &str, all: &'a [Description]) -> Vec<&'a Description> {
    let found = index(all);
    // Stem to how much it counts: 1 for a word of the need, less for a synonym.
    let mut wanted: Vec<BTreeMap<String, f64>> = Vec::new();
    let mut seen = BTreeSet::new();
    for word in words(need) {
        let own = stem(word);
        if !seen.insert(own.clone()) {
            continue;
        }
        let mut same: BTreeMap<String, f64> = SYNONYMS
            .iter()
            .filter(|group| group.iter().any(|w| stem(w) == own))
            .flat_map(|group| group.iter().map(|w| (stem(w), SYNONYM)))
            .collect();
        for (said, meant) in ALIASES {
            if stem(said) == own {
                same.insert(stem(meant), 1.0);
            }
        }
        same.insert(own, 1.0);
        wanted.push(same);
    }

    let components = found.len() as u32;
    let rarity = |word: &str| {
        let holders = found.iter().filter(|i| i.0.contains_key(word)).count() as u32;
        (1.0 + f64::from(components) / f64::from(holders.max(1))).ln()
    };
    let mut scored: Vec<(f64, f64, &Description)> = all
        .iter()
        .zip(&found)
        .filter_map(|(d, index)| {
            // Each word of the need counts once, through its best synonym.
            let score: f64 = wanted
                .iter()
                .map(|same| {
                    same.iter()
                        .filter_map(|(word, factor)| {
                            Some(factor * index.0.get(word)? * rarity(word))
                        })
                        .fold(0.0, f64::max)
                })
                .sum();
            // Between equals, the one that has the words as they were said.
            let said: f64 = words(need)
                .filter_map(|word| {
                    let word = stem(word);
                    Some(index.0.get(&word)? * rarity(&word))
                })
                .sum();
            (score > 0.0).then_some((score, said, d))
        })
        .collect();
    scored.sort_by(|a, b| {
        b.0.total_cmp(&a.0)
            .then(b.1.total_cmp(&a.1))
            .then(a.2.name.cmp(b.2.name))
    });
    scored.into_iter().map(|(_, _, d)| d).collect()
}
