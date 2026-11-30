// Generated from actual pinned Pi renderDiff output. Pi MIT / jsdiff BSD-3-Clause.
const REFERENCE: &[Reference] = &[
    Reference {
        name: "empty",
        source: "",
        lines: &[ReferenceLine {
            text: "",
            kind: Kind::Context,
            changes: &[],
        }],
    },
    Reference {
        name: "context",
        source: " 12 unchanged\n     ...\n@@ header",
        lines: &[
            ReferenceLine {
                text: " 12 unchanged",
                kind: Kind::Context,
                changes: &[],
            },
            ReferenceLine {
                text: "     ...",
                kind: Kind::Context,
                changes: &[],
            },
            ReferenceLine {
                text: "@@ header",
                kind: Kind::Context,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "tabs",
        source: " 2 context\ttab\n+3 added\ttab\nraw\ttab",
        lines: &[
            ReferenceLine {
                text: " 2 context   tab",
                kind: Kind::Context,
                changes: &[],
            },
            ReferenceLine {
                text: "+3 added   tab",
                kind: Kind::Added,
                changes: &[],
            },
            ReferenceLine {
                text: "raw\ttab",
                kind: Kind::Context,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "standalone",
        source: "+7 added\ncontext\n-8 removed",
        lines: &[
            ReferenceLine {
                text: "+7 added",
                kind: Kind::Added,
                changes: &[],
            },
            ReferenceLine {
                text: "context",
                kind: Kind::Context,
                changes: &[],
            },
            ReferenceLine {
                text: "-8 removed",
                kind: Kind::Removed,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "blocks",
        source: "-1 old one\n-2 old two\n+1 new one\n+2 new two",
        lines: &[
            ReferenceLine {
                text: "-1 old one",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "-2 old two",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 new one",
                kind: Kind::Added,
                changes: &[],
            },
            ReferenceLine {
                text: "+2 new two",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "pair",
        source: "-1 return old;\n+1 return new;",
        lines: &[
            ReferenceLine {
                text: "-1 return old;",
                kind: Kind::Removed,
                changes: &[(10, 13)],
            },
            ReferenceLine {
                text: "+1 return new;",
                kind: Kind::Added,
                changes: &[(10, 13)],
            },
        ],
    },
    Reference {
        name: "indent",
        source: "-12   old name\n+12   new name",
        lines: &[
            ReferenceLine {
                text: "-12   old name",
                kind: Kind::Removed,
                changes: &[(6, 9)],
            },
            ReferenceLine {
                text: "+12   new name",
                kind: Kind::Added,
                changes: &[(6, 9)],
            },
        ],
    },
    Reference {
        name: "equal",
        source: "-1 same text\n+1 same text",
        lines: &[
            ReferenceLine {
                text: "-1 same text",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 same text",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "whitespace",
        source: "-1 foo   bar baz\n+1 foo qux  baz",
        lines: &[
            ReferenceLine {
                text: "-1 foo   bar baz",
                kind: Kind::Removed,
                changes: &[(9, 12)],
            },
            ReferenceLine {
                text: "+1 foo qux  baz",
                kind: Kind::Added,
                changes: &[(7, 11)],
            },
        ],
    },
    Reference {
        name: "insert",
        source: "-1 foo baz\n+1 foo bar baz",
        lines: &[
            ReferenceLine {
                text: "-1 foo baz",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 foo bar baz",
                kind: Kind::Added,
                changes: &[(7, 11)],
            },
        ],
    },
    Reference {
        name: "delete",
        source: "-1 foo bar baz\n+1 foo baz",
        lines: &[
            ReferenceLine {
                text: "-1 foo bar baz",
                kind: Kind::Removed,
                changes: &[(7, 11)],
            },
            ReferenceLine {
                text: "+1 foo baz",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "punctuation",
        source: "-1 name(old, value)\n+1 name(new, value)",
        lines: &[
            ReferenceLine {
                text: "-1 name(old, value)",
                kind: Kind::Removed,
                changes: &[(8, 11)],
            },
            ReferenceLine {
                text: "+1 name(new, value)",
                kind: Kind::Added,
                changes: &[(8, 11)],
            },
        ],
    },
    Reference {
        name: "repetition",
        source: "-1 one two one three\n+1 one one two three",
        lines: &[
            ReferenceLine {
                text: "-1 one two one three",
                kind: Kind::Removed,
                changes: &[(7, 11)],
            },
            ReferenceLine {
                text: "+1 one one two three",
                kind: Kind::Added,
                changes: &[(11, 15)],
            },
        ],
    },
    Reference {
        name: "latin",
        source: "-1 café Ångström\n+1 cafe Ångström",
        lines: &[
            ReferenceLine {
                text: "-1 café Ångström",
                kind: Kind::Removed,
                changes: &[(3, 8)],
            },
            ReferenceLine {
                text: "+1 cafe Ångström",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "unicode",
        source: "-1 界👩‍💻 é\n+1 文👩‍💻 é",
        lines: &[
            ReferenceLine {
                text: "-1 界👩‍💻 é",
                kind: Kind::Removed,
                changes: &[(3, 6), (18, 21)],
            },
            ReferenceLine {
                text: "+1 文👩‍💻 é",
                kind: Kind::Added,
                changes: &[(3, 6), (18, 20)],
            },
        ],
    },
    Reference {
        name: "empty_content",
        source: "-1 \n+1 a\n 2 ",
        lines: &[
            ReferenceLine {
                text: "-1 ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 a",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: " 2 ",
                kind: Kind::Context,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "empty_number",
        source: "+ added\n- removed\n  context",
        lines: &[
            ReferenceLine {
                text: "+ added",
                kind: Kind::Added,
                changes: &[],
            },
            ReferenceLine {
                text: "- removed",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "  context",
                kind: Kind::Context,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "greedy_number",
        source: "+ 12x\n- 34y\n  17 suffix",
        lines: &[
            ReferenceLine {
                text: "+ 12x",
                kind: Kind::Added,
                changes: &[],
            },
            ReferenceLine {
                text: "- 34y",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "  17 suffix",
                kind: Kind::Context,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "trailing",
        source: "-1 old\n+1 new\n",
        lines: &[
            ReferenceLine {
                text: "-1 old",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 new",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "",
                kind: Kind::Context,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "crlf",
        source: "-1 old\r\n+1 new\r\n",
        lines: &[
            ReferenceLine {
                text: "-1 old\r",
                kind: Kind::Context,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 new\r",
                kind: Kind::Context,
                changes: &[],
            },
            ReferenceLine {
                text: "",
                kind: Kind::Context,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "unicode_space",
        source: "+ 23 value\n- 23 other\n 8 context",
        lines: &[
            ReferenceLine {
                text: "+ 23 value",
                kind: Kind::Added,
                changes: &[],
            },
            ReferenceLine {
                text: "- 23 other",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: " 8 context",
                kind: Kind::Context,
                changes: &[],
            },
        ],
    },
];
