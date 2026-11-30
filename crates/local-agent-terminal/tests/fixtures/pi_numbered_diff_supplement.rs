// Supplemental original Pi/jsdiff observations; Pi MIT / jsdiff BSD-3-Clause.
const SUPPLEMENT: &[Reference] = &[
    Reference {
        name: "finite-0-0",
        source: "-1 \n+1 ",
        lines: &[
            ReferenceLine {
                text: "-1 ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-0-1",
        source: "-1 \n+1 a",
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
        ],
    },
    Reference {
        name: "finite-0-2",
        source: "-1 \n+1  ",
        lines: &[
            ReferenceLine {
                text: "-1 ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1  ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-0-3",
        source: "-1 \n+1 _",
        lines: &[
            ReferenceLine {
                text: "-1 ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 _",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-0-4",
        source: "-1 \n+1 界",
        lines: &[
            ReferenceLine {
                text: "-1 ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 界",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-0-5",
        source: "-1 \n+1 é",
        lines: &[
            ReferenceLine {
                text: "-1 ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 é",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-0-6",
        source: "-1 \n+1 aa",
        lines: &[
            ReferenceLine {
                text: "-1 ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 aa",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-0-7",
        source: "-1 \n+1 a ",
        lines: &[
            ReferenceLine {
                text: "-1 ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 a ",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-0-8",
        source: "-1 \n+1 a_",
        lines: &[
            ReferenceLine {
                text: "-1 ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 a_",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-0-9",
        source: "-1 \n+1 a界",
        lines: &[
            ReferenceLine {
                text: "-1 ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 a界",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-0-10",
        source: "-1 \n+1 aé",
        lines: &[
            ReferenceLine {
                text: "-1 ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 aé",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-0-11",
        source: "-1 \n+1  a",
        lines: &[
            ReferenceLine {
                text: "-1 ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1  a",
                kind: Kind::Added,
                changes: &[(4, 5)],
            },
        ],
    },
    Reference {
        name: "finite-0-12",
        source: "-1 \n+1   ",
        lines: &[
            ReferenceLine {
                text: "-1 ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1   ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-0-13",
        source: "-1 \n+1  _",
        lines: &[
            ReferenceLine {
                text: "-1 ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1  _",
                kind: Kind::Added,
                changes: &[(4, 5)],
            },
        ],
    },
    Reference {
        name: "finite-0-14",
        source: "-1 \n+1  界",
        lines: &[
            ReferenceLine {
                text: "-1 ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1  界",
                kind: Kind::Added,
                changes: &[(4, 7)],
            },
        ],
    },
    Reference {
        name: "finite-0-15",
        source: "-1 \n+1  é",
        lines: &[
            ReferenceLine {
                text: "-1 ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1  é",
                kind: Kind::Added,
                changes: &[(4, 7)],
            },
        ],
    },
    Reference {
        name: "finite-0-16",
        source: "-1 \n+1 _a",
        lines: &[
            ReferenceLine {
                text: "-1 ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 _a",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-0-17",
        source: "-1 \n+1 _ ",
        lines: &[
            ReferenceLine {
                text: "-1 ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 _ ",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-0-18",
        source: "-1 \n+1 __",
        lines: &[
            ReferenceLine {
                text: "-1 ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 __",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-0-19",
        source: "-1 \n+1 _界",
        lines: &[
            ReferenceLine {
                text: "-1 ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 _界",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-0-20",
        source: "-1 \n+1 _é",
        lines: &[
            ReferenceLine {
                text: "-1 ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 _é",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-0-21",
        source: "-1 \n+1 界a",
        lines: &[
            ReferenceLine {
                text: "-1 ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 界a",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-0-22",
        source: "-1 \n+1 界 ",
        lines: &[
            ReferenceLine {
                text: "-1 ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 界 ",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-0-23",
        source: "-1 \n+1 界_",
        lines: &[
            ReferenceLine {
                text: "-1 ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 界_",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-0-24",
        source: "-1 \n+1 界界",
        lines: &[
            ReferenceLine {
                text: "-1 ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 界界",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-0-25",
        source: "-1 \n+1 界é",
        lines: &[
            ReferenceLine {
                text: "-1 ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 界é",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-0-26",
        source: "-1 \n+1 éa",
        lines: &[
            ReferenceLine {
                text: "-1 ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 éa",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-0-27",
        source: "-1 \n+1 é ",
        lines: &[
            ReferenceLine {
                text: "-1 ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 é ",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-0-28",
        source: "-1 \n+1 é_",
        lines: &[
            ReferenceLine {
                text: "-1 ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 é_",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-0-29",
        source: "-1 \n+1 é界",
        lines: &[
            ReferenceLine {
                text: "-1 ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 é界",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-0-30",
        source: "-1 \n+1 éé",
        lines: &[
            ReferenceLine {
                text: "-1 ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 éé",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-1-0",
        source: "-1 a\n+1 ",
        lines: &[
            ReferenceLine {
                text: "-1 a",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1 ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-1-1",
        source: "-1 a\n+1 a",
        lines: &[
            ReferenceLine {
                text: "-1 a",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 a",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-1-2",
        source: "-1 a\n+1  ",
        lines: &[
            ReferenceLine {
                text: "-1 a",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1  ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-1-3",
        source: "-1 a\n+1 _",
        lines: &[
            ReferenceLine {
                text: "-1 a",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1 _",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-1-4",
        source: "-1 a\n+1 界",
        lines: &[
            ReferenceLine {
                text: "-1 a",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1 界",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-1-5",
        source: "-1 a\n+1 é",
        lines: &[
            ReferenceLine {
                text: "-1 a",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1 é",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-1-6",
        source: "-1 a\n+1 aa",
        lines: &[
            ReferenceLine {
                text: "-1 a",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1 aa",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-1-7",
        source: "-1 a\n+1 a ",
        lines: &[
            ReferenceLine {
                text: "-1 a ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 a ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-1-8",
        source: "-1 a\n+1 a_",
        lines: &[
            ReferenceLine {
                text: "-1 a",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1 a_",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-1-9",
        source: "-1 a\n+1 a界",
        lines: &[
            ReferenceLine {
                text: "-1 a",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 a界",
                kind: Kind::Added,
                changes: &[(4, 7)],
            },
        ],
    },
    Reference {
        name: "finite-1-10",
        source: "-1 a\n+1 aé",
        lines: &[
            ReferenceLine {
                text: "-1 a",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1 aé",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-1-11",
        source: "-1 a\n+1  a",
        lines: &[
            ReferenceLine {
                text: "-1  a",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1  a",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-1-12",
        source: "-1 a\n+1   ",
        lines: &[
            ReferenceLine {
                text: "-1 a",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1   ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-1-13",
        source: "-1 a\n+1  _",
        lines: &[
            ReferenceLine {
                text: "-1 a",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1  _",
                kind: Kind::Added,
                changes: &[(4, 5)],
            },
        ],
    },
    Reference {
        name: "finite-1-14",
        source: "-1 a\n+1  界",
        lines: &[
            ReferenceLine {
                text: "-1 a",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1  界",
                kind: Kind::Added,
                changes: &[(4, 7)],
            },
        ],
    },
    Reference {
        name: "finite-1-15",
        source: "-1 a\n+1  é",
        lines: &[
            ReferenceLine {
                text: "-1 a",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1  é",
                kind: Kind::Added,
                changes: &[(4, 7)],
            },
        ],
    },
    Reference {
        name: "finite-1-16",
        source: "-1 a\n+1 _a",
        lines: &[
            ReferenceLine {
                text: "-1 a",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1 _a",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-1-17",
        source: "-1 a\n+1 _ ",
        lines: &[
            ReferenceLine {
                text: "-1 a",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1 _ ",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-1-18",
        source: "-1 a\n+1 __",
        lines: &[
            ReferenceLine {
                text: "-1 a",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1 __",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-1-19",
        source: "-1 a\n+1 _界",
        lines: &[
            ReferenceLine {
                text: "-1 a",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1 _界",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-1-20",
        source: "-1 a\n+1 _é",
        lines: &[
            ReferenceLine {
                text: "-1 a",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1 _é",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-1-21",
        source: "-1 a\n+1 界a",
        lines: &[
            ReferenceLine {
                text: "-1 a",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 界a",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-1-22",
        source: "-1 a\n+1 界 ",
        lines: &[
            ReferenceLine {
                text: "-1 a",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1 界 ",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-1-23",
        source: "-1 a\n+1 界_",
        lines: &[
            ReferenceLine {
                text: "-1 a",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1 界_",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-1-24",
        source: "-1 a\n+1 界界",
        lines: &[
            ReferenceLine {
                text: "-1 a",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1 界界",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-1-25",
        source: "-1 a\n+1 界é",
        lines: &[
            ReferenceLine {
                text: "-1 a",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1 界é",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-1-26",
        source: "-1 a\n+1 éa",
        lines: &[
            ReferenceLine {
                text: "-1 a",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 éa",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-1-27",
        source: "-1 a\n+1 é ",
        lines: &[
            ReferenceLine {
                text: "-1 a",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1 é ",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-1-28",
        source: "-1 a\n+1 é_",
        lines: &[
            ReferenceLine {
                text: "-1 a",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1 é_",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-1-29",
        source: "-1 a\n+1 é界",
        lines: &[
            ReferenceLine {
                text: "-1 a",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1 é界",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-1-30",
        source: "-1 a\n+1 éé",
        lines: &[
            ReferenceLine {
                text: "-1 a",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1 éé",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-2-0",
        source: "-1  \n+1 ",
        lines: &[
            ReferenceLine {
                text: "-1  ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-2-1",
        source: "-1  \n+1 a",
        lines: &[
            ReferenceLine {
                text: "-1  ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 a",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-2-2",
        source: "-1  \n+1  ",
        lines: &[
            ReferenceLine {
                text: "-1  ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1  ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-2-3",
        source: "-1  \n+1 _",
        lines: &[
            ReferenceLine {
                text: "-1  ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 _",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-2-4",
        source: "-1  \n+1 界",
        lines: &[
            ReferenceLine {
                text: "-1  ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 界",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-2-5",
        source: "-1  \n+1 é",
        lines: &[
            ReferenceLine {
                text: "-1  ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 é",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-2-6",
        source: "-1  \n+1 aa",
        lines: &[
            ReferenceLine {
                text: "-1  ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 aa",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-2-7",
        source: "-1  \n+1 a ",
        lines: &[
            ReferenceLine {
                text: "-1  ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 a ",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-2-8",
        source: "-1  \n+1 a_",
        lines: &[
            ReferenceLine {
                text: "-1  ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 a_",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-2-9",
        source: "-1  \n+1 a界",
        lines: &[
            ReferenceLine {
                text: "-1  ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 a界",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-2-10",
        source: "-1  \n+1 aé",
        lines: &[
            ReferenceLine {
                text: "-1  ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 aé",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-2-11",
        source: "-1  \n+1  a",
        lines: &[
            ReferenceLine {
                text: "-1  ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1  a",
                kind: Kind::Added,
                changes: &[(4, 5)],
            },
        ],
    },
    Reference {
        name: "finite-2-12",
        source: "-1  \n+1   ",
        lines: &[
            ReferenceLine {
                text: "-1   ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1   ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-2-13",
        source: "-1  \n+1  _",
        lines: &[
            ReferenceLine {
                text: "-1  ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1  _",
                kind: Kind::Added,
                changes: &[(4, 5)],
            },
        ],
    },
    Reference {
        name: "finite-2-14",
        source: "-1  \n+1  界",
        lines: &[
            ReferenceLine {
                text: "-1  ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1  界",
                kind: Kind::Added,
                changes: &[(4, 7)],
            },
        ],
    },
    Reference {
        name: "finite-2-15",
        source: "-1  \n+1  é",
        lines: &[
            ReferenceLine {
                text: "-1  ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1  é",
                kind: Kind::Added,
                changes: &[(4, 7)],
            },
        ],
    },
    Reference {
        name: "finite-2-16",
        source: "-1  \n+1 _a",
        lines: &[
            ReferenceLine {
                text: "-1  ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 _a",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-2-17",
        source: "-1  \n+1 _ ",
        lines: &[
            ReferenceLine {
                text: "-1  ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 _ ",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-2-18",
        source: "-1  \n+1 __",
        lines: &[
            ReferenceLine {
                text: "-1  ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 __",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-2-19",
        source: "-1  \n+1 _界",
        lines: &[
            ReferenceLine {
                text: "-1  ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 _界",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-2-20",
        source: "-1  \n+1 _é",
        lines: &[
            ReferenceLine {
                text: "-1  ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 _é",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-2-21",
        source: "-1  \n+1 界a",
        lines: &[
            ReferenceLine {
                text: "-1  ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 界a",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-2-22",
        source: "-1  \n+1 界 ",
        lines: &[
            ReferenceLine {
                text: "-1  ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 界 ",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-2-23",
        source: "-1  \n+1 界_",
        lines: &[
            ReferenceLine {
                text: "-1  ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 界_",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-2-24",
        source: "-1  \n+1 界界",
        lines: &[
            ReferenceLine {
                text: "-1  ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 界界",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-2-25",
        source: "-1  \n+1 界é",
        lines: &[
            ReferenceLine {
                text: "-1  ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 界é",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-2-26",
        source: "-1  \n+1 éa",
        lines: &[
            ReferenceLine {
                text: "-1  ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 éa",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-2-27",
        source: "-1  \n+1 é ",
        lines: &[
            ReferenceLine {
                text: "-1  ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 é ",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-2-28",
        source: "-1  \n+1 é_",
        lines: &[
            ReferenceLine {
                text: "-1  ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 é_",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-2-29",
        source: "-1  \n+1 é界",
        lines: &[
            ReferenceLine {
                text: "-1  ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 é界",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-2-30",
        source: "-1  \n+1 éé",
        lines: &[
            ReferenceLine {
                text: "-1  ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 éé",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-3-0",
        source: "-1 _\n+1 ",
        lines: &[
            ReferenceLine {
                text: "-1 _",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1 ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-3-1",
        source: "-1 _\n+1 a",
        lines: &[
            ReferenceLine {
                text: "-1 _",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1 a",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-3-2",
        source: "-1 _\n+1  ",
        lines: &[
            ReferenceLine {
                text: "-1 _",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1  ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-3-3",
        source: "-1 _\n+1 _",
        lines: &[
            ReferenceLine {
                text: "-1 _",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 _",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-3-4",
        source: "-1 _\n+1 界",
        lines: &[
            ReferenceLine {
                text: "-1 _",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1 界",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-3-5",
        source: "-1 _\n+1 é",
        lines: &[
            ReferenceLine {
                text: "-1 _",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1 é",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-3-6",
        source: "-1 _\n+1 aa",
        lines: &[
            ReferenceLine {
                text: "-1 _",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1 aa",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-3-7",
        source: "-1 _\n+1 a ",
        lines: &[
            ReferenceLine {
                text: "-1 _",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1 a ",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-3-8",
        source: "-1 _\n+1 a_",
        lines: &[
            ReferenceLine {
                text: "-1 _",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1 a_",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-3-9",
        source: "-1 _\n+1 a界",
        lines: &[
            ReferenceLine {
                text: "-1 _",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1 a界",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-3-10",
        source: "-1 _\n+1 aé",
        lines: &[
            ReferenceLine {
                text: "-1 _",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1 aé",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-3-11",
        source: "-1 _\n+1  a",
        lines: &[
            ReferenceLine {
                text: "-1 _",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1  a",
                kind: Kind::Added,
                changes: &[(4, 5)],
            },
        ],
    },
    Reference {
        name: "finite-3-12",
        source: "-1 _\n+1   ",
        lines: &[
            ReferenceLine {
                text: "-1 _",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1   ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-3-13",
        source: "-1 _\n+1  _",
        lines: &[
            ReferenceLine {
                text: "-1  _",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1  _",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-3-14",
        source: "-1 _\n+1  界",
        lines: &[
            ReferenceLine {
                text: "-1 _",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1  界",
                kind: Kind::Added,
                changes: &[(4, 7)],
            },
        ],
    },
    Reference {
        name: "finite-3-15",
        source: "-1 _\n+1  é",
        lines: &[
            ReferenceLine {
                text: "-1 _",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1  é",
                kind: Kind::Added,
                changes: &[(4, 7)],
            },
        ],
    },
    Reference {
        name: "finite-3-16",
        source: "-1 _\n+1 _a",
        lines: &[
            ReferenceLine {
                text: "-1 _",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1 _a",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-3-17",
        source: "-1 _\n+1 _ ",
        lines: &[
            ReferenceLine {
                text: "-1 _ ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 _ ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-3-18",
        source: "-1 _\n+1 __",
        lines: &[
            ReferenceLine {
                text: "-1 _",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1 __",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-3-19",
        source: "-1 _\n+1 _界",
        lines: &[
            ReferenceLine {
                text: "-1 _",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 _界",
                kind: Kind::Added,
                changes: &[(4, 7)],
            },
        ],
    },
    Reference {
        name: "finite-3-20",
        source: "-1 _\n+1 _é",
        lines: &[
            ReferenceLine {
                text: "-1 _",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1 _é",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-3-21",
        source: "-1 _\n+1 界a",
        lines: &[
            ReferenceLine {
                text: "-1 _",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1 界a",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-3-22",
        source: "-1 _\n+1 界 ",
        lines: &[
            ReferenceLine {
                text: "-1 _",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1 界 ",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-3-23",
        source: "-1 _\n+1 界_",
        lines: &[
            ReferenceLine {
                text: "-1 _",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 界_",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-3-24",
        source: "-1 _\n+1 界界",
        lines: &[
            ReferenceLine {
                text: "-1 _",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1 界界",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-3-25",
        source: "-1 _\n+1 界é",
        lines: &[
            ReferenceLine {
                text: "-1 _",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1 界é",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-3-26",
        source: "-1 _\n+1 éa",
        lines: &[
            ReferenceLine {
                text: "-1 _",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1 éa",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-3-27",
        source: "-1 _\n+1 é ",
        lines: &[
            ReferenceLine {
                text: "-1 _",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1 é ",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-3-28",
        source: "-1 _\n+1 é_",
        lines: &[
            ReferenceLine {
                text: "-1 _",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 é_",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-3-29",
        source: "-1 _\n+1 é界",
        lines: &[
            ReferenceLine {
                text: "-1 _",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1 é界",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-3-30",
        source: "-1 _\n+1 éé",
        lines: &[
            ReferenceLine {
                text: "-1 _",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1 éé",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-4-0",
        source: "-1 界\n+1 ",
        lines: &[
            ReferenceLine {
                text: "-1 界",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-4-1",
        source: "-1 界\n+1 a",
        lines: &[
            ReferenceLine {
                text: "-1 界",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 a",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-4-2",
        source: "-1 界\n+1  ",
        lines: &[
            ReferenceLine {
                text: "-1 界",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1  ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-4-3",
        source: "-1 界\n+1 _",
        lines: &[
            ReferenceLine {
                text: "-1 界",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 _",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-4-4",
        source: "-1 界\n+1 界",
        lines: &[
            ReferenceLine {
                text: "-1 界",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 界",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-4-5",
        source: "-1 界\n+1 é",
        lines: &[
            ReferenceLine {
                text: "-1 界",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 é",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-4-6",
        source: "-1 界\n+1 aa",
        lines: &[
            ReferenceLine {
                text: "-1 界",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 aa",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-4-7",
        source: "-1 界\n+1 a ",
        lines: &[
            ReferenceLine {
                text: "-1 界",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 a ",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-4-8",
        source: "-1 界\n+1 a_",
        lines: &[
            ReferenceLine {
                text: "-1 界",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 a_",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-4-9",
        source: "-1 界\n+1 a界",
        lines: &[
            ReferenceLine {
                text: "-1 界",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 a界",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-4-10",
        source: "-1 界\n+1 aé",
        lines: &[
            ReferenceLine {
                text: "-1 界",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 aé",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-4-11",
        source: "-1 界\n+1  a",
        lines: &[
            ReferenceLine {
                text: "-1 界",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1  a",
                kind: Kind::Added,
                changes: &[(4, 5)],
            },
        ],
    },
    Reference {
        name: "finite-4-12",
        source: "-1 界\n+1   ",
        lines: &[
            ReferenceLine {
                text: "-1 界",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1   ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-4-13",
        source: "-1 界\n+1  _",
        lines: &[
            ReferenceLine {
                text: "-1 界",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1  _",
                kind: Kind::Added,
                changes: &[(4, 5)],
            },
        ],
    },
    Reference {
        name: "finite-4-14",
        source: "-1 界\n+1  界",
        lines: &[
            ReferenceLine {
                text: "-1  界",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1  界",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-4-15",
        source: "-1 界\n+1  é",
        lines: &[
            ReferenceLine {
                text: "-1 界",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1  é",
                kind: Kind::Added,
                changes: &[(4, 7)],
            },
        ],
    },
    Reference {
        name: "finite-4-16",
        source: "-1 界\n+1 _a",
        lines: &[
            ReferenceLine {
                text: "-1 界",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 _a",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-4-17",
        source: "-1 界\n+1 _ ",
        lines: &[
            ReferenceLine {
                text: "-1 界",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 _ ",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-4-18",
        source: "-1 界\n+1 __",
        lines: &[
            ReferenceLine {
                text: "-1 界",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 __",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-4-19",
        source: "-1 界\n+1 _界",
        lines: &[
            ReferenceLine {
                text: "-1 界",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 _界",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-4-20",
        source: "-1 界\n+1 _é",
        lines: &[
            ReferenceLine {
                text: "-1 界",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 _é",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-4-21",
        source: "-1 界\n+1 界a",
        lines: &[
            ReferenceLine {
                text: "-1 界",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 界a",
                kind: Kind::Added,
                changes: &[(6, 7)],
            },
        ],
    },
    Reference {
        name: "finite-4-22",
        source: "-1 界\n+1 界 ",
        lines: &[
            ReferenceLine {
                text: "-1 界 ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 界 ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-4-23",
        source: "-1 界\n+1 界_",
        lines: &[
            ReferenceLine {
                text: "-1 界",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 界_",
                kind: Kind::Added,
                changes: &[(6, 7)],
            },
        ],
    },
    Reference {
        name: "finite-4-24",
        source: "-1 界\n+1 界界",
        lines: &[
            ReferenceLine {
                text: "-1 界",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 界界",
                kind: Kind::Added,
                changes: &[(6, 9)],
            },
        ],
    },
    Reference {
        name: "finite-4-25",
        source: "-1 界\n+1 界é",
        lines: &[
            ReferenceLine {
                text: "-1 界",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 界é",
                kind: Kind::Added,
                changes: &[(6, 9)],
            },
        ],
    },
    Reference {
        name: "finite-4-26",
        source: "-1 界\n+1 éa",
        lines: &[
            ReferenceLine {
                text: "-1 界",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 éa",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-4-27",
        source: "-1 界\n+1 é ",
        lines: &[
            ReferenceLine {
                text: "-1 界",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 é ",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-4-28",
        source: "-1 界\n+1 é_",
        lines: &[
            ReferenceLine {
                text: "-1 界",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 é_",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-4-29",
        source: "-1 界\n+1 é界",
        lines: &[
            ReferenceLine {
                text: "-1 界",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 é界",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-4-30",
        source: "-1 界\n+1 éé",
        lines: &[
            ReferenceLine {
                text: "-1 界",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 éé",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-5-0",
        source: "-1 é\n+1 ",
        lines: &[
            ReferenceLine {
                text: "-1 é",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-5-1",
        source: "-1 é\n+1 a",
        lines: &[
            ReferenceLine {
                text: "-1 é",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 a",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-5-2",
        source: "-1 é\n+1  ",
        lines: &[
            ReferenceLine {
                text: "-1 é",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1  ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-5-3",
        source: "-1 é\n+1 _",
        lines: &[
            ReferenceLine {
                text: "-1 é",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 _",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-5-4",
        source: "-1 é\n+1 界",
        lines: &[
            ReferenceLine {
                text: "-1 é",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 界",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-5-5",
        source: "-1 é\n+1 é",
        lines: &[
            ReferenceLine {
                text: "-1 é",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 é",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-5-6",
        source: "-1 é\n+1 aa",
        lines: &[
            ReferenceLine {
                text: "-1 é",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 aa",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-5-7",
        source: "-1 é\n+1 a ",
        lines: &[
            ReferenceLine {
                text: "-1 é",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 a ",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-5-8",
        source: "-1 é\n+1 a_",
        lines: &[
            ReferenceLine {
                text: "-1 é",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 a_",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-5-9",
        source: "-1 é\n+1 a界",
        lines: &[
            ReferenceLine {
                text: "-1 é",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 a界",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-5-10",
        source: "-1 é\n+1 aé",
        lines: &[
            ReferenceLine {
                text: "-1 é",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1 aé",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-5-11",
        source: "-1 é\n+1  a",
        lines: &[
            ReferenceLine {
                text: "-1 é",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1  a",
                kind: Kind::Added,
                changes: &[(4, 5)],
            },
        ],
    },
    Reference {
        name: "finite-5-12",
        source: "-1 é\n+1   ",
        lines: &[
            ReferenceLine {
                text: "-1 é",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1   ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-5-13",
        source: "-1 é\n+1  _",
        lines: &[
            ReferenceLine {
                text: "-1 é",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1  _",
                kind: Kind::Added,
                changes: &[(4, 5)],
            },
        ],
    },
    Reference {
        name: "finite-5-14",
        source: "-1 é\n+1  界",
        lines: &[
            ReferenceLine {
                text: "-1 é",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1  界",
                kind: Kind::Added,
                changes: &[(4, 7)],
            },
        ],
    },
    Reference {
        name: "finite-5-15",
        source: "-1 é\n+1  é",
        lines: &[
            ReferenceLine {
                text: "-1  é",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1  é",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-5-16",
        source: "-1 é\n+1 _a",
        lines: &[
            ReferenceLine {
                text: "-1 é",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 _a",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-5-17",
        source: "-1 é\n+1 _ ",
        lines: &[
            ReferenceLine {
                text: "-1 é",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 _ ",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-5-18",
        source: "-1 é\n+1 __",
        lines: &[
            ReferenceLine {
                text: "-1 é",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 __",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-5-19",
        source: "-1 é\n+1 _界",
        lines: &[
            ReferenceLine {
                text: "-1 é",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 _界",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-5-20",
        source: "-1 é\n+1 _é",
        lines: &[
            ReferenceLine {
                text: "-1 é",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1 _é",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-5-21",
        source: "-1 é\n+1 界a",
        lines: &[
            ReferenceLine {
                text: "-1 é",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 界a",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-5-22",
        source: "-1 é\n+1 界 ",
        lines: &[
            ReferenceLine {
                text: "-1 é",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 界 ",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-5-23",
        source: "-1 é\n+1 界_",
        lines: &[
            ReferenceLine {
                text: "-1 é",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 界_",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-5-24",
        source: "-1 é\n+1 界界",
        lines: &[
            ReferenceLine {
                text: "-1 é",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 界界",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-5-25",
        source: "-1 é\n+1 界é",
        lines: &[
            ReferenceLine {
                text: "-1 é",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 界é",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-5-26",
        source: "-1 é\n+1 éa",
        lines: &[
            ReferenceLine {
                text: "-1 é",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 éa",
                kind: Kind::Added,
                changes: &[(6, 7)],
            },
        ],
    },
    Reference {
        name: "finite-5-27",
        source: "-1 é\n+1 é ",
        lines: &[
            ReferenceLine {
                text: "-1 é ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 é ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-5-28",
        source: "-1 é\n+1 é_",
        lines: &[
            ReferenceLine {
                text: "-1 é",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 é_",
                kind: Kind::Added,
                changes: &[(6, 7)],
            },
        ],
    },
    Reference {
        name: "finite-5-29",
        source: "-1 é\n+1 é界",
        lines: &[
            ReferenceLine {
                text: "-1 é",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 é界",
                kind: Kind::Added,
                changes: &[(6, 9)],
            },
        ],
    },
    Reference {
        name: "finite-5-30",
        source: "-1 é\n+1 éé",
        lines: &[
            ReferenceLine {
                text: "-1 é",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 éé",
                kind: Kind::Added,
                changes: &[(6, 9)],
            },
        ],
    },
    Reference {
        name: "finite-6-0",
        source: "-1 aa\n+1 ",
        lines: &[
            ReferenceLine {
                text: "-1 aa",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-6-1",
        source: "-1 aa\n+1 a",
        lines: &[
            ReferenceLine {
                text: "-1 aa",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 a",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-6-2",
        source: "-1 aa\n+1  ",
        lines: &[
            ReferenceLine {
                text: "-1 aa",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1  ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-6-3",
        source: "-1 aa\n+1 _",
        lines: &[
            ReferenceLine {
                text: "-1 aa",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 _",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-6-4",
        source: "-1 aa\n+1 界",
        lines: &[
            ReferenceLine {
                text: "-1 aa",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 界",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-6-5",
        source: "-1 aa\n+1 é",
        lines: &[
            ReferenceLine {
                text: "-1 aa",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 é",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-6-6",
        source: "-1 aa\n+1 aa",
        lines: &[
            ReferenceLine {
                text: "-1 aa",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 aa",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-6-7",
        source: "-1 aa\n+1 a ",
        lines: &[
            ReferenceLine {
                text: "-1 aa",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 a ",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-6-8",
        source: "-1 aa\n+1 a_",
        lines: &[
            ReferenceLine {
                text: "-1 aa",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 a_",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-6-9",
        source: "-1 aa\n+1 a界",
        lines: &[
            ReferenceLine {
                text: "-1 aa",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 a界",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-6-10",
        source: "-1 aa\n+1 aé",
        lines: &[
            ReferenceLine {
                text: "-1 aa",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 aé",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-6-11",
        source: "-1 aa\n+1  a",
        lines: &[
            ReferenceLine {
                text: "-1 aa",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1  a",
                kind: Kind::Added,
                changes: &[(4, 5)],
            },
        ],
    },
    Reference {
        name: "finite-6-12",
        source: "-1 aa\n+1   ",
        lines: &[
            ReferenceLine {
                text: "-1 aa",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1   ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-6-13",
        source: "-1 aa\n+1  _",
        lines: &[
            ReferenceLine {
                text: "-1 aa",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1  _",
                kind: Kind::Added,
                changes: &[(4, 5)],
            },
        ],
    },
    Reference {
        name: "finite-6-14",
        source: "-1 aa\n+1  界",
        lines: &[
            ReferenceLine {
                text: "-1 aa",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1  界",
                kind: Kind::Added,
                changes: &[(4, 7)],
            },
        ],
    },
    Reference {
        name: "finite-6-15",
        source: "-1 aa\n+1  é",
        lines: &[
            ReferenceLine {
                text: "-1 aa",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1  é",
                kind: Kind::Added,
                changes: &[(4, 7)],
            },
        ],
    },
    Reference {
        name: "finite-6-16",
        source: "-1 aa\n+1 _a",
        lines: &[
            ReferenceLine {
                text: "-1 aa",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 _a",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-6-17",
        source: "-1 aa\n+1 _ ",
        lines: &[
            ReferenceLine {
                text: "-1 aa",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 _ ",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-6-18",
        source: "-1 aa\n+1 __",
        lines: &[
            ReferenceLine {
                text: "-1 aa",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 __",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-6-19",
        source: "-1 aa\n+1 _界",
        lines: &[
            ReferenceLine {
                text: "-1 aa",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 _界",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-6-20",
        source: "-1 aa\n+1 _é",
        lines: &[
            ReferenceLine {
                text: "-1 aa",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 _é",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-6-21",
        source: "-1 aa\n+1 界a",
        lines: &[
            ReferenceLine {
                text: "-1 aa",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 界a",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-6-22",
        source: "-1 aa\n+1 界 ",
        lines: &[
            ReferenceLine {
                text: "-1 aa",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 界 ",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-6-23",
        source: "-1 aa\n+1 界_",
        lines: &[
            ReferenceLine {
                text: "-1 aa",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 界_",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-6-24",
        source: "-1 aa\n+1 界界",
        lines: &[
            ReferenceLine {
                text: "-1 aa",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 界界",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-6-25",
        source: "-1 aa\n+1 界é",
        lines: &[
            ReferenceLine {
                text: "-1 aa",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 界é",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-6-26",
        source: "-1 aa\n+1 éa",
        lines: &[
            ReferenceLine {
                text: "-1 aa",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 éa",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-6-27",
        source: "-1 aa\n+1 é ",
        lines: &[
            ReferenceLine {
                text: "-1 aa",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 é ",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-6-28",
        source: "-1 aa\n+1 é_",
        lines: &[
            ReferenceLine {
                text: "-1 aa",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 é_",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-6-29",
        source: "-1 aa\n+1 é界",
        lines: &[
            ReferenceLine {
                text: "-1 aa",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 é界",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-6-30",
        source: "-1 aa\n+1 éé",
        lines: &[
            ReferenceLine {
                text: "-1 aa",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 éé",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-7-0",
        source: "-1 a \n+1 ",
        lines: &[
            ReferenceLine {
                text: "-1 a ",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-7-1",
        source: "-1 a \n+1 a",
        lines: &[
            ReferenceLine {
                text: "-1 a",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 a",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-7-2",
        source: "-1 a \n+1  ",
        lines: &[
            ReferenceLine {
                text: "-1 a ",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1  ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-7-3",
        source: "-1 a \n+1 _",
        lines: &[
            ReferenceLine {
                text: "-1 a ",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 _",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-7-4",
        source: "-1 a \n+1 界",
        lines: &[
            ReferenceLine {
                text: "-1 a ",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 界",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-7-5",
        source: "-1 a \n+1 é",
        lines: &[
            ReferenceLine {
                text: "-1 a ",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 é",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-7-6",
        source: "-1 a \n+1 aa",
        lines: &[
            ReferenceLine {
                text: "-1 a ",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 aa",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-7-7",
        source: "-1 a \n+1 a ",
        lines: &[
            ReferenceLine {
                text: "-1 a ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 a ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-7-8",
        source: "-1 a \n+1 a_",
        lines: &[
            ReferenceLine {
                text: "-1 a ",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 a_",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-7-9",
        source: "-1 a \n+1 a界",
        lines: &[
            ReferenceLine {
                text: "-1 a",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 a界",
                kind: Kind::Added,
                changes: &[(4, 7)],
            },
        ],
    },
    Reference {
        name: "finite-7-10",
        source: "-1 a \n+1 aé",
        lines: &[
            ReferenceLine {
                text: "-1 a ",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 aé",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-7-11",
        source: "-1 a \n+1  a",
        lines: &[
            ReferenceLine {
                text: "-1  a",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1  a",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-7-12",
        source: "-1 a \n+1   ",
        lines: &[
            ReferenceLine {
                text: "-1 a ",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1   ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-7-13",
        source: "-1 a \n+1  _",
        lines: &[
            ReferenceLine {
                text: "-1 a ",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1  _",
                kind: Kind::Added,
                changes: &[(4, 5)],
            },
        ],
    },
    Reference {
        name: "finite-7-14",
        source: "-1 a \n+1  界",
        lines: &[
            ReferenceLine {
                text: "-1 a ",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1  界",
                kind: Kind::Added,
                changes: &[(4, 7)],
            },
        ],
    },
    Reference {
        name: "finite-7-15",
        source: "-1 a \n+1  é",
        lines: &[
            ReferenceLine {
                text: "-1 a ",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1  é",
                kind: Kind::Added,
                changes: &[(4, 7)],
            },
        ],
    },
    Reference {
        name: "finite-7-16",
        source: "-1 a \n+1 _a",
        lines: &[
            ReferenceLine {
                text: "-1 a ",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 _a",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-7-17",
        source: "-1 a \n+1 _ ",
        lines: &[
            ReferenceLine {
                text: "-1 a ",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 _ ",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-7-18",
        source: "-1 a \n+1 __",
        lines: &[
            ReferenceLine {
                text: "-1 a ",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 __",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-7-19",
        source: "-1 a \n+1 _界",
        lines: &[
            ReferenceLine {
                text: "-1 a ",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 _界",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-7-20",
        source: "-1 a \n+1 _é",
        lines: &[
            ReferenceLine {
                text: "-1 a ",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 _é",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-7-21",
        source: "-1 a \n+1 界a",
        lines: &[
            ReferenceLine {
                text: "-1 a",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 界a",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-7-22",
        source: "-1 a \n+1 界 ",
        lines: &[
            ReferenceLine {
                text: "-1 a ",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 界 ",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-7-23",
        source: "-1 a \n+1 界_",
        lines: &[
            ReferenceLine {
                text: "-1 a ",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 界_",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-7-24",
        source: "-1 a \n+1 界界",
        lines: &[
            ReferenceLine {
                text: "-1 a ",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 界界",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-7-25",
        source: "-1 a \n+1 界é",
        lines: &[
            ReferenceLine {
                text: "-1 a ",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 界é",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-7-26",
        source: "-1 a \n+1 éa",
        lines: &[
            ReferenceLine {
                text: "-1 a",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 éa",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-7-27",
        source: "-1 a \n+1 é ",
        lines: &[
            ReferenceLine {
                text: "-1 a ",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 é ",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-7-28",
        source: "-1 a \n+1 é_",
        lines: &[
            ReferenceLine {
                text: "-1 a ",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 é_",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-7-29",
        source: "-1 a \n+1 é界",
        lines: &[
            ReferenceLine {
                text: "-1 a ",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 é界",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-7-30",
        source: "-1 a \n+1 éé",
        lines: &[
            ReferenceLine {
                text: "-1 a ",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 éé",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-8-0",
        source: "-1 a_\n+1 ",
        lines: &[
            ReferenceLine {
                text: "-1 a_",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-8-1",
        source: "-1 a_\n+1 a",
        lines: &[
            ReferenceLine {
                text: "-1 a_",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 a",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-8-2",
        source: "-1 a_\n+1  ",
        lines: &[
            ReferenceLine {
                text: "-1 a_",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1  ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-8-3",
        source: "-1 a_\n+1 _",
        lines: &[
            ReferenceLine {
                text: "-1 a_",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 _",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-8-4",
        source: "-1 a_\n+1 界",
        lines: &[
            ReferenceLine {
                text: "-1 a_",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 界",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-8-5",
        source: "-1 a_\n+1 é",
        lines: &[
            ReferenceLine {
                text: "-1 a_",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 é",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-8-6",
        source: "-1 a_\n+1 aa",
        lines: &[
            ReferenceLine {
                text: "-1 a_",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 aa",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-8-7",
        source: "-1 a_\n+1 a ",
        lines: &[
            ReferenceLine {
                text: "-1 a_",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 a ",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-8-8",
        source: "-1 a_\n+1 a_",
        lines: &[
            ReferenceLine {
                text: "-1 a_",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 a_",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-8-9",
        source: "-1 a_\n+1 a界",
        lines: &[
            ReferenceLine {
                text: "-1 a_",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 a界",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-8-10",
        source: "-1 a_\n+1 aé",
        lines: &[
            ReferenceLine {
                text: "-1 a_",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 aé",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-8-11",
        source: "-1 a_\n+1  a",
        lines: &[
            ReferenceLine {
                text: "-1 a_",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1  a",
                kind: Kind::Added,
                changes: &[(4, 5)],
            },
        ],
    },
    Reference {
        name: "finite-8-12",
        source: "-1 a_\n+1   ",
        lines: &[
            ReferenceLine {
                text: "-1 a_",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1   ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-8-13",
        source: "-1 a_\n+1  _",
        lines: &[
            ReferenceLine {
                text: "-1 a_",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1  _",
                kind: Kind::Added,
                changes: &[(4, 5)],
            },
        ],
    },
    Reference {
        name: "finite-8-14",
        source: "-1 a_\n+1  界",
        lines: &[
            ReferenceLine {
                text: "-1 a_",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1  界",
                kind: Kind::Added,
                changes: &[(4, 7)],
            },
        ],
    },
    Reference {
        name: "finite-8-15",
        source: "-1 a_\n+1  é",
        lines: &[
            ReferenceLine {
                text: "-1 a_",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1  é",
                kind: Kind::Added,
                changes: &[(4, 7)],
            },
        ],
    },
    Reference {
        name: "finite-8-16",
        source: "-1 a_\n+1 _a",
        lines: &[
            ReferenceLine {
                text: "-1 a_",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 _a",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-8-17",
        source: "-1 a_\n+1 _ ",
        lines: &[
            ReferenceLine {
                text: "-1 a_",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 _ ",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-8-18",
        source: "-1 a_\n+1 __",
        lines: &[
            ReferenceLine {
                text: "-1 a_",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 __",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-8-19",
        source: "-1 a_\n+1 _界",
        lines: &[
            ReferenceLine {
                text: "-1 a_",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 _界",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-8-20",
        source: "-1 a_\n+1 _é",
        lines: &[
            ReferenceLine {
                text: "-1 a_",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 _é",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-8-21",
        source: "-1 a_\n+1 界a",
        lines: &[
            ReferenceLine {
                text: "-1 a_",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 界a",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-8-22",
        source: "-1 a_\n+1 界 ",
        lines: &[
            ReferenceLine {
                text: "-1 a_",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 界 ",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-8-23",
        source: "-1 a_\n+1 界_",
        lines: &[
            ReferenceLine {
                text: "-1 a_",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 界_",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-8-24",
        source: "-1 a_\n+1 界界",
        lines: &[
            ReferenceLine {
                text: "-1 a_",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 界界",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-8-25",
        source: "-1 a_\n+1 界é",
        lines: &[
            ReferenceLine {
                text: "-1 a_",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 界é",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-8-26",
        source: "-1 a_\n+1 éa",
        lines: &[
            ReferenceLine {
                text: "-1 a_",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 éa",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-8-27",
        source: "-1 a_\n+1 é ",
        lines: &[
            ReferenceLine {
                text: "-1 a_",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 é ",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-8-28",
        source: "-1 a_\n+1 é_",
        lines: &[
            ReferenceLine {
                text: "-1 a_",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 é_",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-8-29",
        source: "-1 a_\n+1 é界",
        lines: &[
            ReferenceLine {
                text: "-1 a_",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 é界",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-8-30",
        source: "-1 a_\n+1 éé",
        lines: &[
            ReferenceLine {
                text: "-1 a_",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 éé",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-9-0",
        source: "-1 a界\n+1 ",
        lines: &[
            ReferenceLine {
                text: "-1 a界",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-9-1",
        source: "-1 a界\n+1 a",
        lines: &[
            ReferenceLine {
                text: "-1 a界",
                kind: Kind::Removed,
                changes: &[(4, 7)],
            },
            ReferenceLine {
                text: "+1 a",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-9-2",
        source: "-1 a界\n+1  ",
        lines: &[
            ReferenceLine {
                text: "-1 a界",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1  ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-9-3",
        source: "-1 a界\n+1 _",
        lines: &[
            ReferenceLine {
                text: "-1 a界",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 _",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-9-4",
        source: "-1 a界\n+1 界",
        lines: &[
            ReferenceLine {
                text: "-1 a界",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1 界",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-9-5",
        source: "-1 a界\n+1 é",
        lines: &[
            ReferenceLine {
                text: "-1 a界",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 é",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-9-6",
        source: "-1 a界\n+1 aa",
        lines: &[
            ReferenceLine {
                text: "-1 a界",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 aa",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-9-7",
        source: "-1 a界\n+1 a ",
        lines: &[
            ReferenceLine {
                text: "-1 a 界",
                kind: Kind::Removed,
                changes: &[(5, 8)],
            },
            ReferenceLine {
                text: "+1 a ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-9-8",
        source: "-1 a界\n+1 a_",
        lines: &[
            ReferenceLine {
                text: "-1 a界",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 a_",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-9-9",
        source: "-1 a界\n+1 a界",
        lines: &[
            ReferenceLine {
                text: "-1 a界",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 a界",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-9-10",
        source: "-1 a界\n+1 aé",
        lines: &[
            ReferenceLine {
                text: "-1 a界",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 aé",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-9-11",
        source: "-1 a界\n+1  a",
        lines: &[
            ReferenceLine {
                text: "-1  a界",
                kind: Kind::Removed,
                changes: &[(5, 8)],
            },
            ReferenceLine {
                text: "+1  a",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-9-12",
        source: "-1 a界\n+1   ",
        lines: &[
            ReferenceLine {
                text: "-1 a界",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1   ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-9-13",
        source: "-1 a界\n+1  _",
        lines: &[
            ReferenceLine {
                text: "-1 a界",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1  _",
                kind: Kind::Added,
                changes: &[(4, 5)],
            },
        ],
    },
    Reference {
        name: "finite-9-14",
        source: "-1 a界\n+1  界",
        lines: &[
            ReferenceLine {
                text: "-1 a 界",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1  界",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-9-15",
        source: "-1 a界\n+1  é",
        lines: &[
            ReferenceLine {
                text: "-1 a界",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1  é",
                kind: Kind::Added,
                changes: &[(4, 7)],
            },
        ],
    },
    Reference {
        name: "finite-9-16",
        source: "-1 a界\n+1 _a",
        lines: &[
            ReferenceLine {
                text: "-1 a界",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 _a",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-9-17",
        source: "-1 a界\n+1 _ ",
        lines: &[
            ReferenceLine {
                text: "-1 a界",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 _ ",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-9-18",
        source: "-1 a界\n+1 __",
        lines: &[
            ReferenceLine {
                text: "-1 a界",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 __",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-9-19",
        source: "-1 a界\n+1 _界",
        lines: &[
            ReferenceLine {
                text: "-1 a界",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1 _界",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-9-20",
        source: "-1 a界\n+1 _é",
        lines: &[
            ReferenceLine {
                text: "-1 a界",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 _é",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-9-21",
        source: "-1 a界\n+1 界a",
        lines: &[
            ReferenceLine {
                text: "-1 a界",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1 界a",
                kind: Kind::Added,
                changes: &[(6, 7)],
            },
        ],
    },
    Reference {
        name: "finite-9-22",
        source: "-1 a界\n+1 界 ",
        lines: &[
            ReferenceLine {
                text: "-1 a界 ",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1 界 ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-9-23",
        source: "-1 a界\n+1 界_",
        lines: &[
            ReferenceLine {
                text: "-1 a界",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1 界_",
                kind: Kind::Added,
                changes: &[(6, 7)],
            },
        ],
    },
    Reference {
        name: "finite-9-24",
        source: "-1 a界\n+1 界界",
        lines: &[
            ReferenceLine {
                text: "-1 a界",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1 界界",
                kind: Kind::Added,
                changes: &[(6, 9)],
            },
        ],
    },
    Reference {
        name: "finite-9-25",
        source: "-1 a界\n+1 界é",
        lines: &[
            ReferenceLine {
                text: "-1 a界",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1 界é",
                kind: Kind::Added,
                changes: &[(6, 9)],
            },
        ],
    },
    Reference {
        name: "finite-9-26",
        source: "-1 a界\n+1 éa",
        lines: &[
            ReferenceLine {
                text: "-1 a界",
                kind: Kind::Removed,
                changes: &[(4, 7)],
            },
            ReferenceLine {
                text: "+1 éa",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-9-27",
        source: "-1 a界\n+1 é ",
        lines: &[
            ReferenceLine {
                text: "-1 a界",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 é ",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-9-28",
        source: "-1 a界\n+1 é_",
        lines: &[
            ReferenceLine {
                text: "-1 a界",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 é_",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-9-29",
        source: "-1 a界\n+1 é界",
        lines: &[
            ReferenceLine {
                text: "-1 a界",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1 é界",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-9-30",
        source: "-1 a界\n+1 éé",
        lines: &[
            ReferenceLine {
                text: "-1 a界",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 éé",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-10-0",
        source: "-1 aé\n+1 ",
        lines: &[
            ReferenceLine {
                text: "-1 aé",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-10-1",
        source: "-1 aé\n+1 a",
        lines: &[
            ReferenceLine {
                text: "-1 aé",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 a",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-10-2",
        source: "-1 aé\n+1  ",
        lines: &[
            ReferenceLine {
                text: "-1 aé",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1  ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-10-3",
        source: "-1 aé\n+1 _",
        lines: &[
            ReferenceLine {
                text: "-1 aé",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 _",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-10-4",
        source: "-1 aé\n+1 界",
        lines: &[
            ReferenceLine {
                text: "-1 aé",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 界",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-10-5",
        source: "-1 aé\n+1 é",
        lines: &[
            ReferenceLine {
                text: "-1 aé",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 é",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-10-6",
        source: "-1 aé\n+1 aa",
        lines: &[
            ReferenceLine {
                text: "-1 aé",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 aa",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-10-7",
        source: "-1 aé\n+1 a ",
        lines: &[
            ReferenceLine {
                text: "-1 aé",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 a ",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-10-8",
        source: "-1 aé\n+1 a_",
        lines: &[
            ReferenceLine {
                text: "-1 aé",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 a_",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-10-9",
        source: "-1 aé\n+1 a界",
        lines: &[
            ReferenceLine {
                text: "-1 aé",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 a界",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-10-10",
        source: "-1 aé\n+1 aé",
        lines: &[
            ReferenceLine {
                text: "-1 aé",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 aé",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-10-11",
        source: "-1 aé\n+1  a",
        lines: &[
            ReferenceLine {
                text: "-1 aé",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1  a",
                kind: Kind::Added,
                changes: &[(4, 5)],
            },
        ],
    },
    Reference {
        name: "finite-10-12",
        source: "-1 aé\n+1   ",
        lines: &[
            ReferenceLine {
                text: "-1 aé",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1   ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-10-13",
        source: "-1 aé\n+1  _",
        lines: &[
            ReferenceLine {
                text: "-1 aé",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1  _",
                kind: Kind::Added,
                changes: &[(4, 5)],
            },
        ],
    },
    Reference {
        name: "finite-10-14",
        source: "-1 aé\n+1  界",
        lines: &[
            ReferenceLine {
                text: "-1 aé",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1  界",
                kind: Kind::Added,
                changes: &[(4, 7)],
            },
        ],
    },
    Reference {
        name: "finite-10-15",
        source: "-1 aé\n+1  é",
        lines: &[
            ReferenceLine {
                text: "-1 aé",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1  é",
                kind: Kind::Added,
                changes: &[(4, 5)],
            },
        ],
    },
    Reference {
        name: "finite-10-16",
        source: "-1 aé\n+1 _a",
        lines: &[
            ReferenceLine {
                text: "-1 aé",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 _a",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-10-17",
        source: "-1 aé\n+1 _ ",
        lines: &[
            ReferenceLine {
                text: "-1 aé",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 _ ",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-10-18",
        source: "-1 aé\n+1 __",
        lines: &[
            ReferenceLine {
                text: "-1 aé",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 __",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-10-19",
        source: "-1 aé\n+1 _界",
        lines: &[
            ReferenceLine {
                text: "-1 aé",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 _界",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-10-20",
        source: "-1 aé\n+1 _é",
        lines: &[
            ReferenceLine {
                text: "-1 aé",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 _é",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-10-21",
        source: "-1 aé\n+1 界a",
        lines: &[
            ReferenceLine {
                text: "-1 aé",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 界a",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-10-22",
        source: "-1 aé\n+1 界 ",
        lines: &[
            ReferenceLine {
                text: "-1 aé",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 界 ",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-10-23",
        source: "-1 aé\n+1 界_",
        lines: &[
            ReferenceLine {
                text: "-1 aé",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 界_",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-10-24",
        source: "-1 aé\n+1 界界",
        lines: &[
            ReferenceLine {
                text: "-1 aé",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 界界",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-10-25",
        source: "-1 aé\n+1 界é",
        lines: &[
            ReferenceLine {
                text: "-1 aé",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 界é",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-10-26",
        source: "-1 aé\n+1 éa",
        lines: &[
            ReferenceLine {
                text: "-1 aé",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 éa",
                kind: Kind::Added,
                changes: &[(3, 4), (6, 7)],
            },
        ],
    },
    Reference {
        name: "finite-10-27",
        source: "-1 aé\n+1 é ",
        lines: &[
            ReferenceLine {
                text: "-1 aé ",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 é ",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-10-28",
        source: "-1 aé\n+1 é_",
        lines: &[
            ReferenceLine {
                text: "-1 aé",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 é_",
                kind: Kind::Added,
                changes: &[(3, 4), (6, 7)],
            },
        ],
    },
    Reference {
        name: "finite-10-29",
        source: "-1 aé\n+1 é界",
        lines: &[
            ReferenceLine {
                text: "-1 aé",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 é界",
                kind: Kind::Added,
                changes: &[(3, 4), (6, 9)],
            },
        ],
    },
    Reference {
        name: "finite-10-30",
        source: "-1 aé\n+1 éé",
        lines: &[
            ReferenceLine {
                text: "-1 aé",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 éé",
                kind: Kind::Added,
                changes: &[(3, 4), (6, 9)],
            },
        ],
    },
    Reference {
        name: "finite-11-0",
        source: "-1  a\n+1 ",
        lines: &[
            ReferenceLine {
                text: "-1  a",
                kind: Kind::Removed,
                changes: &[(4, 5)],
            },
            ReferenceLine {
                text: "+1 ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-11-1",
        source: "-1  a\n+1 a",
        lines: &[
            ReferenceLine {
                text: "-1 a",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 a",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-11-2",
        source: "-1  a\n+1  ",
        lines: &[
            ReferenceLine {
                text: "-1  a",
                kind: Kind::Removed,
                changes: &[(4, 5)],
            },
            ReferenceLine {
                text: "+1  ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-11-3",
        source: "-1  a\n+1 _",
        lines: &[
            ReferenceLine {
                text: "-1  a",
                kind: Kind::Removed,
                changes: &[(4, 5)],
            },
            ReferenceLine {
                text: "+1 _",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-11-4",
        source: "-1  a\n+1 界",
        lines: &[
            ReferenceLine {
                text: "-1  a",
                kind: Kind::Removed,
                changes: &[(4, 5)],
            },
            ReferenceLine {
                text: "+1 界",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-11-5",
        source: "-1  a\n+1 é",
        lines: &[
            ReferenceLine {
                text: "-1  a",
                kind: Kind::Removed,
                changes: &[(4, 5)],
            },
            ReferenceLine {
                text: "+1 é",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-11-6",
        source: "-1  a\n+1 aa",
        lines: &[
            ReferenceLine {
                text: "-1  a",
                kind: Kind::Removed,
                changes: &[(4, 5)],
            },
            ReferenceLine {
                text: "+1 aa",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-11-7",
        source: "-1  a\n+1 a ",
        lines: &[
            ReferenceLine {
                text: "-1 a ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 a ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-11-8",
        source: "-1  a\n+1 a_",
        lines: &[
            ReferenceLine {
                text: "-1  a",
                kind: Kind::Removed,
                changes: &[(4, 5)],
            },
            ReferenceLine {
                text: "+1 a_",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-11-9",
        source: "-1  a\n+1 a界",
        lines: &[
            ReferenceLine {
                text: "-1 a",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 a界",
                kind: Kind::Added,
                changes: &[(4, 7)],
            },
        ],
    },
    Reference {
        name: "finite-11-10",
        source: "-1  a\n+1 aé",
        lines: &[
            ReferenceLine {
                text: "-1  a",
                kind: Kind::Removed,
                changes: &[(4, 5)],
            },
            ReferenceLine {
                text: "+1 aé",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-11-11",
        source: "-1  a\n+1  a",
        lines: &[
            ReferenceLine {
                text: "-1  a",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1  a",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-11-12",
        source: "-1  a\n+1   ",
        lines: &[
            ReferenceLine {
                text: "-1  a",
                kind: Kind::Removed,
                changes: &[(4, 5)],
            },
            ReferenceLine {
                text: "+1   ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-11-13",
        source: "-1  a\n+1  _",
        lines: &[
            ReferenceLine {
                text: "-1  a",
                kind: Kind::Removed,
                changes: &[(4, 5)],
            },
            ReferenceLine {
                text: "+1  _",
                kind: Kind::Added,
                changes: &[(4, 5)],
            },
        ],
    },
    Reference {
        name: "finite-11-14",
        source: "-1  a\n+1  界",
        lines: &[
            ReferenceLine {
                text: "-1  a",
                kind: Kind::Removed,
                changes: &[(4, 5)],
            },
            ReferenceLine {
                text: "+1  界",
                kind: Kind::Added,
                changes: &[(4, 7)],
            },
        ],
    },
    Reference {
        name: "finite-11-15",
        source: "-1  a\n+1  é",
        lines: &[
            ReferenceLine {
                text: "-1  a",
                kind: Kind::Removed,
                changes: &[(4, 5)],
            },
            ReferenceLine {
                text: "+1  é",
                kind: Kind::Added,
                changes: &[(4, 7)],
            },
        ],
    },
    Reference {
        name: "finite-11-16",
        source: "-1  a\n+1 _a",
        lines: &[
            ReferenceLine {
                text: "-1  a",
                kind: Kind::Removed,
                changes: &[(4, 5)],
            },
            ReferenceLine {
                text: "+1 _a",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-11-17",
        source: "-1  a\n+1 _ ",
        lines: &[
            ReferenceLine {
                text: "-1  a",
                kind: Kind::Removed,
                changes: &[(4, 5)],
            },
            ReferenceLine {
                text: "+1 _ ",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-11-18",
        source: "-1  a\n+1 __",
        lines: &[
            ReferenceLine {
                text: "-1  a",
                kind: Kind::Removed,
                changes: &[(4, 5)],
            },
            ReferenceLine {
                text: "+1 __",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-11-19",
        source: "-1  a\n+1 _界",
        lines: &[
            ReferenceLine {
                text: "-1  a",
                kind: Kind::Removed,
                changes: &[(4, 5)],
            },
            ReferenceLine {
                text: "+1 _界",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-11-20",
        source: "-1  a\n+1 _é",
        lines: &[
            ReferenceLine {
                text: "-1  a",
                kind: Kind::Removed,
                changes: &[(4, 5)],
            },
            ReferenceLine {
                text: "+1 _é",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-11-21",
        source: "-1  a\n+1 界a",
        lines: &[
            ReferenceLine {
                text: "-1 a",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 界a",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-11-22",
        source: "-1  a\n+1 界 ",
        lines: &[
            ReferenceLine {
                text: "-1  a",
                kind: Kind::Removed,
                changes: &[(4, 5)],
            },
            ReferenceLine {
                text: "+1 界 ",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-11-23",
        source: "-1  a\n+1 界_",
        lines: &[
            ReferenceLine {
                text: "-1  a",
                kind: Kind::Removed,
                changes: &[(4, 5)],
            },
            ReferenceLine {
                text: "+1 界_",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-11-24",
        source: "-1  a\n+1 界界",
        lines: &[
            ReferenceLine {
                text: "-1  a",
                kind: Kind::Removed,
                changes: &[(4, 5)],
            },
            ReferenceLine {
                text: "+1 界界",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-11-25",
        source: "-1  a\n+1 界é",
        lines: &[
            ReferenceLine {
                text: "-1  a",
                kind: Kind::Removed,
                changes: &[(4, 5)],
            },
            ReferenceLine {
                text: "+1 界é",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-11-26",
        source: "-1  a\n+1 éa",
        lines: &[
            ReferenceLine {
                text: "-1 a",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 éa",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-11-27",
        source: "-1  a\n+1 é ",
        lines: &[
            ReferenceLine {
                text: "-1  a",
                kind: Kind::Removed,
                changes: &[(4, 5)],
            },
            ReferenceLine {
                text: "+1 é ",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-11-28",
        source: "-1  a\n+1 é_",
        lines: &[
            ReferenceLine {
                text: "-1  a",
                kind: Kind::Removed,
                changes: &[(4, 5)],
            },
            ReferenceLine {
                text: "+1 é_",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-11-29",
        source: "-1  a\n+1 é界",
        lines: &[
            ReferenceLine {
                text: "-1  a",
                kind: Kind::Removed,
                changes: &[(4, 5)],
            },
            ReferenceLine {
                text: "+1 é界",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-11-30",
        source: "-1  a\n+1 éé",
        lines: &[
            ReferenceLine {
                text: "-1  a",
                kind: Kind::Removed,
                changes: &[(4, 5)],
            },
            ReferenceLine {
                text: "+1 éé",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-12-0",
        source: "-1   \n+1 ",
        lines: &[
            ReferenceLine {
                text: "-1   ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-12-1",
        source: "-1   \n+1 a",
        lines: &[
            ReferenceLine {
                text: "-1   ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 a",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-12-2",
        source: "-1   \n+1  ",
        lines: &[
            ReferenceLine {
                text: "-1  ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1  ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-12-3",
        source: "-1   \n+1 _",
        lines: &[
            ReferenceLine {
                text: "-1   ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 _",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-12-4",
        source: "-1   \n+1 界",
        lines: &[
            ReferenceLine {
                text: "-1   ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 界",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-12-5",
        source: "-1   \n+1 é",
        lines: &[
            ReferenceLine {
                text: "-1   ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 é",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-12-6",
        source: "-1   \n+1 aa",
        lines: &[
            ReferenceLine {
                text: "-1   ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 aa",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-12-7",
        source: "-1   \n+1 a ",
        lines: &[
            ReferenceLine {
                text: "-1   ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 a ",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-12-8",
        source: "-1   \n+1 a_",
        lines: &[
            ReferenceLine {
                text: "-1   ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 a_",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-12-9",
        source: "-1   \n+1 a界",
        lines: &[
            ReferenceLine {
                text: "-1   ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 a界",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-12-10",
        source: "-1   \n+1 aé",
        lines: &[
            ReferenceLine {
                text: "-1   ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 aé",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-12-11",
        source: "-1   \n+1  a",
        lines: &[
            ReferenceLine {
                text: "-1   ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1  a",
                kind: Kind::Added,
                changes: &[(4, 5)],
            },
        ],
    },
    Reference {
        name: "finite-12-12",
        source: "-1   \n+1   ",
        lines: &[
            ReferenceLine {
                text: "-1   ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1   ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-12-13",
        source: "-1   \n+1  _",
        lines: &[
            ReferenceLine {
                text: "-1   ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1  _",
                kind: Kind::Added,
                changes: &[(4, 5)],
            },
        ],
    },
    Reference {
        name: "finite-12-14",
        source: "-1   \n+1  界",
        lines: &[
            ReferenceLine {
                text: "-1   ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1  界",
                kind: Kind::Added,
                changes: &[(4, 7)],
            },
        ],
    },
    Reference {
        name: "finite-12-15",
        source: "-1   \n+1  é",
        lines: &[
            ReferenceLine {
                text: "-1   ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1  é",
                kind: Kind::Added,
                changes: &[(4, 7)],
            },
        ],
    },
    Reference {
        name: "finite-12-16",
        source: "-1   \n+1 _a",
        lines: &[
            ReferenceLine {
                text: "-1   ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 _a",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-12-17",
        source: "-1   \n+1 _ ",
        lines: &[
            ReferenceLine {
                text: "-1   ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 _ ",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-12-18",
        source: "-1   \n+1 __",
        lines: &[
            ReferenceLine {
                text: "-1   ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 __",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-12-19",
        source: "-1   \n+1 _界",
        lines: &[
            ReferenceLine {
                text: "-1   ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 _界",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-12-20",
        source: "-1   \n+1 _é",
        lines: &[
            ReferenceLine {
                text: "-1   ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 _é",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-12-21",
        source: "-1   \n+1 界a",
        lines: &[
            ReferenceLine {
                text: "-1   ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 界a",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-12-22",
        source: "-1   \n+1 界 ",
        lines: &[
            ReferenceLine {
                text: "-1   ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 界 ",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-12-23",
        source: "-1   \n+1 界_",
        lines: &[
            ReferenceLine {
                text: "-1   ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 界_",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-12-24",
        source: "-1   \n+1 界界",
        lines: &[
            ReferenceLine {
                text: "-1   ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 界界",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-12-25",
        source: "-1   \n+1 界é",
        lines: &[
            ReferenceLine {
                text: "-1   ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 界é",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-12-26",
        source: "-1   \n+1 éa",
        lines: &[
            ReferenceLine {
                text: "-1   ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 éa",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-12-27",
        source: "-1   \n+1 é ",
        lines: &[
            ReferenceLine {
                text: "-1   ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 é ",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-12-28",
        source: "-1   \n+1 é_",
        lines: &[
            ReferenceLine {
                text: "-1   ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 é_",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-12-29",
        source: "-1   \n+1 é界",
        lines: &[
            ReferenceLine {
                text: "-1   ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 é界",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-12-30",
        source: "-1   \n+1 éé",
        lines: &[
            ReferenceLine {
                text: "-1   ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 éé",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-13-0",
        source: "-1  _\n+1 ",
        lines: &[
            ReferenceLine {
                text: "-1  _",
                kind: Kind::Removed,
                changes: &[(4, 5)],
            },
            ReferenceLine {
                text: "+1 ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-13-1",
        source: "-1  _\n+1 a",
        lines: &[
            ReferenceLine {
                text: "-1  _",
                kind: Kind::Removed,
                changes: &[(4, 5)],
            },
            ReferenceLine {
                text: "+1 a",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-13-2",
        source: "-1  _\n+1  ",
        lines: &[
            ReferenceLine {
                text: "-1  _",
                kind: Kind::Removed,
                changes: &[(4, 5)],
            },
            ReferenceLine {
                text: "+1  ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-13-3",
        source: "-1  _\n+1 _",
        lines: &[
            ReferenceLine {
                text: "-1 _",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 _",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-13-4",
        source: "-1  _\n+1 界",
        lines: &[
            ReferenceLine {
                text: "-1  _",
                kind: Kind::Removed,
                changes: &[(4, 5)],
            },
            ReferenceLine {
                text: "+1 界",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-13-5",
        source: "-1  _\n+1 é",
        lines: &[
            ReferenceLine {
                text: "-1  _",
                kind: Kind::Removed,
                changes: &[(4, 5)],
            },
            ReferenceLine {
                text: "+1 é",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-13-6",
        source: "-1  _\n+1 aa",
        lines: &[
            ReferenceLine {
                text: "-1  _",
                kind: Kind::Removed,
                changes: &[(4, 5)],
            },
            ReferenceLine {
                text: "+1 aa",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-13-7",
        source: "-1  _\n+1 a ",
        lines: &[
            ReferenceLine {
                text: "-1  _",
                kind: Kind::Removed,
                changes: &[(4, 5)],
            },
            ReferenceLine {
                text: "+1 a ",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-13-8",
        source: "-1  _\n+1 a_",
        lines: &[
            ReferenceLine {
                text: "-1  _",
                kind: Kind::Removed,
                changes: &[(4, 5)],
            },
            ReferenceLine {
                text: "+1 a_",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-13-9",
        source: "-1  _\n+1 a界",
        lines: &[
            ReferenceLine {
                text: "-1  _",
                kind: Kind::Removed,
                changes: &[(4, 5)],
            },
            ReferenceLine {
                text: "+1 a界",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-13-10",
        source: "-1  _\n+1 aé",
        lines: &[
            ReferenceLine {
                text: "-1  _",
                kind: Kind::Removed,
                changes: &[(4, 5)],
            },
            ReferenceLine {
                text: "+1 aé",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-13-11",
        source: "-1  _\n+1  a",
        lines: &[
            ReferenceLine {
                text: "-1  _",
                kind: Kind::Removed,
                changes: &[(4, 5)],
            },
            ReferenceLine {
                text: "+1  a",
                kind: Kind::Added,
                changes: &[(4, 5)],
            },
        ],
    },
    Reference {
        name: "finite-13-12",
        source: "-1  _\n+1   ",
        lines: &[
            ReferenceLine {
                text: "-1  _",
                kind: Kind::Removed,
                changes: &[(4, 5)],
            },
            ReferenceLine {
                text: "+1   ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-13-13",
        source: "-1  _\n+1  _",
        lines: &[
            ReferenceLine {
                text: "-1  _",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1  _",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-13-14",
        source: "-1  _\n+1  界",
        lines: &[
            ReferenceLine {
                text: "-1  _",
                kind: Kind::Removed,
                changes: &[(4, 5)],
            },
            ReferenceLine {
                text: "+1  界",
                kind: Kind::Added,
                changes: &[(4, 7)],
            },
        ],
    },
    Reference {
        name: "finite-13-15",
        source: "-1  _\n+1  é",
        lines: &[
            ReferenceLine {
                text: "-1  _",
                kind: Kind::Removed,
                changes: &[(4, 5)],
            },
            ReferenceLine {
                text: "+1  é",
                kind: Kind::Added,
                changes: &[(4, 7)],
            },
        ],
    },
    Reference {
        name: "finite-13-16",
        source: "-1  _\n+1 _a",
        lines: &[
            ReferenceLine {
                text: "-1  _",
                kind: Kind::Removed,
                changes: &[(4, 5)],
            },
            ReferenceLine {
                text: "+1 _a",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-13-17",
        source: "-1  _\n+1 _ ",
        lines: &[
            ReferenceLine {
                text: "-1 _ ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 _ ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-13-18",
        source: "-1  _\n+1 __",
        lines: &[
            ReferenceLine {
                text: "-1  _",
                kind: Kind::Removed,
                changes: &[(4, 5)],
            },
            ReferenceLine {
                text: "+1 __",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-13-19",
        source: "-1  _\n+1 _界",
        lines: &[
            ReferenceLine {
                text: "-1 _",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 _界",
                kind: Kind::Added,
                changes: &[(4, 7)],
            },
        ],
    },
    Reference {
        name: "finite-13-20",
        source: "-1  _\n+1 _é",
        lines: &[
            ReferenceLine {
                text: "-1  _",
                kind: Kind::Removed,
                changes: &[(4, 5)],
            },
            ReferenceLine {
                text: "+1 _é",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-13-21",
        source: "-1  _\n+1 界a",
        lines: &[
            ReferenceLine {
                text: "-1  _",
                kind: Kind::Removed,
                changes: &[(4, 5)],
            },
            ReferenceLine {
                text: "+1 界a",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-13-22",
        source: "-1  _\n+1 界 ",
        lines: &[
            ReferenceLine {
                text: "-1  _",
                kind: Kind::Removed,
                changes: &[(4, 5)],
            },
            ReferenceLine {
                text: "+1 界 ",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-13-23",
        source: "-1  _\n+1 界_",
        lines: &[
            ReferenceLine {
                text: "-1 _",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 界_",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-13-24",
        source: "-1  _\n+1 界界",
        lines: &[
            ReferenceLine {
                text: "-1  _",
                kind: Kind::Removed,
                changes: &[(4, 5)],
            },
            ReferenceLine {
                text: "+1 界界",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-13-25",
        source: "-1  _\n+1 界é",
        lines: &[
            ReferenceLine {
                text: "-1  _",
                kind: Kind::Removed,
                changes: &[(4, 5)],
            },
            ReferenceLine {
                text: "+1 界é",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-13-26",
        source: "-1  _\n+1 éa",
        lines: &[
            ReferenceLine {
                text: "-1  _",
                kind: Kind::Removed,
                changes: &[(4, 5)],
            },
            ReferenceLine {
                text: "+1 éa",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-13-27",
        source: "-1  _\n+1 é ",
        lines: &[
            ReferenceLine {
                text: "-1  _",
                kind: Kind::Removed,
                changes: &[(4, 5)],
            },
            ReferenceLine {
                text: "+1 é ",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-13-28",
        source: "-1  _\n+1 é_",
        lines: &[
            ReferenceLine {
                text: "-1 _",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 é_",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-13-29",
        source: "-1  _\n+1 é界",
        lines: &[
            ReferenceLine {
                text: "-1  _",
                kind: Kind::Removed,
                changes: &[(4, 5)],
            },
            ReferenceLine {
                text: "+1 é界",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-13-30",
        source: "-1  _\n+1 éé",
        lines: &[
            ReferenceLine {
                text: "-1  _",
                kind: Kind::Removed,
                changes: &[(4, 5)],
            },
            ReferenceLine {
                text: "+1 éé",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-14-0",
        source: "-1  界\n+1 ",
        lines: &[
            ReferenceLine {
                text: "-1  界",
                kind: Kind::Removed,
                changes: &[(4, 7)],
            },
            ReferenceLine {
                text: "+1 ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-14-1",
        source: "-1  界\n+1 a",
        lines: &[
            ReferenceLine {
                text: "-1  界",
                kind: Kind::Removed,
                changes: &[(4, 7)],
            },
            ReferenceLine {
                text: "+1 a",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-14-2",
        source: "-1  界\n+1  ",
        lines: &[
            ReferenceLine {
                text: "-1  界",
                kind: Kind::Removed,
                changes: &[(4, 7)],
            },
            ReferenceLine {
                text: "+1  ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-14-3",
        source: "-1  界\n+1 _",
        lines: &[
            ReferenceLine {
                text: "-1  界",
                kind: Kind::Removed,
                changes: &[(4, 7)],
            },
            ReferenceLine {
                text: "+1 _",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-14-4",
        source: "-1  界\n+1 界",
        lines: &[
            ReferenceLine {
                text: "-1 界",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 界",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-14-5",
        source: "-1  界\n+1 é",
        lines: &[
            ReferenceLine {
                text: "-1  界",
                kind: Kind::Removed,
                changes: &[(4, 7)],
            },
            ReferenceLine {
                text: "+1 é",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-14-6",
        source: "-1  界\n+1 aa",
        lines: &[
            ReferenceLine {
                text: "-1  界",
                kind: Kind::Removed,
                changes: &[(4, 7)],
            },
            ReferenceLine {
                text: "+1 aa",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-14-7",
        source: "-1  界\n+1 a ",
        lines: &[
            ReferenceLine {
                text: "-1  界",
                kind: Kind::Removed,
                changes: &[(4, 7)],
            },
            ReferenceLine {
                text: "+1 a ",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-14-8",
        source: "-1  界\n+1 a_",
        lines: &[
            ReferenceLine {
                text: "-1  界",
                kind: Kind::Removed,
                changes: &[(4, 7)],
            },
            ReferenceLine {
                text: "+1 a_",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-14-9",
        source: "-1  界\n+1 a界",
        lines: &[
            ReferenceLine {
                text: "-1 界",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 a界",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-14-10",
        source: "-1  界\n+1 aé",
        lines: &[
            ReferenceLine {
                text: "-1  界",
                kind: Kind::Removed,
                changes: &[(4, 7)],
            },
            ReferenceLine {
                text: "+1 aé",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-14-11",
        source: "-1  界\n+1  a",
        lines: &[
            ReferenceLine {
                text: "-1  界",
                kind: Kind::Removed,
                changes: &[(4, 7)],
            },
            ReferenceLine {
                text: "+1  a",
                kind: Kind::Added,
                changes: &[(4, 5)],
            },
        ],
    },
    Reference {
        name: "finite-14-12",
        source: "-1  界\n+1   ",
        lines: &[
            ReferenceLine {
                text: "-1  界",
                kind: Kind::Removed,
                changes: &[(4, 7)],
            },
            ReferenceLine {
                text: "+1   ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-14-13",
        source: "-1  界\n+1  _",
        lines: &[
            ReferenceLine {
                text: "-1  界",
                kind: Kind::Removed,
                changes: &[(4, 7)],
            },
            ReferenceLine {
                text: "+1  _",
                kind: Kind::Added,
                changes: &[(4, 5)],
            },
        ],
    },
    Reference {
        name: "finite-14-14",
        source: "-1  界\n+1  界",
        lines: &[
            ReferenceLine {
                text: "-1  界",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1  界",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-14-15",
        source: "-1  界\n+1  é",
        lines: &[
            ReferenceLine {
                text: "-1  界",
                kind: Kind::Removed,
                changes: &[(4, 7)],
            },
            ReferenceLine {
                text: "+1  é",
                kind: Kind::Added,
                changes: &[(4, 7)],
            },
        ],
    },
    Reference {
        name: "finite-14-16",
        source: "-1  界\n+1 _a",
        lines: &[
            ReferenceLine {
                text: "-1  界",
                kind: Kind::Removed,
                changes: &[(4, 7)],
            },
            ReferenceLine {
                text: "+1 _a",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-14-17",
        source: "-1  界\n+1 _ ",
        lines: &[
            ReferenceLine {
                text: "-1  界",
                kind: Kind::Removed,
                changes: &[(4, 7)],
            },
            ReferenceLine {
                text: "+1 _ ",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-14-18",
        source: "-1  界\n+1 __",
        lines: &[
            ReferenceLine {
                text: "-1  界",
                kind: Kind::Removed,
                changes: &[(4, 7)],
            },
            ReferenceLine {
                text: "+1 __",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-14-19",
        source: "-1  界\n+1 _界",
        lines: &[
            ReferenceLine {
                text: "-1 界",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 _界",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-14-20",
        source: "-1  界\n+1 _é",
        lines: &[
            ReferenceLine {
                text: "-1  界",
                kind: Kind::Removed,
                changes: &[(4, 7)],
            },
            ReferenceLine {
                text: "+1 _é",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-14-21",
        source: "-1  界\n+1 界a",
        lines: &[
            ReferenceLine {
                text: "-1 界",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 界a",
                kind: Kind::Added,
                changes: &[(6, 7)],
            },
        ],
    },
    Reference {
        name: "finite-14-22",
        source: "-1  界\n+1 界 ",
        lines: &[
            ReferenceLine {
                text: "-1 界 ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 界 ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-14-23",
        source: "-1  界\n+1 界_",
        lines: &[
            ReferenceLine {
                text: "-1 界",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 界_",
                kind: Kind::Added,
                changes: &[(6, 7)],
            },
        ],
    },
    Reference {
        name: "finite-14-24",
        source: "-1  界\n+1 界界",
        lines: &[
            ReferenceLine {
                text: "-1 界",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 界界",
                kind: Kind::Added,
                changes: &[(6, 9)],
            },
        ],
    },
    Reference {
        name: "finite-14-25",
        source: "-1  界\n+1 界é",
        lines: &[
            ReferenceLine {
                text: "-1 界",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 界é",
                kind: Kind::Added,
                changes: &[(6, 9)],
            },
        ],
    },
    Reference {
        name: "finite-14-26",
        source: "-1  界\n+1 éa",
        lines: &[
            ReferenceLine {
                text: "-1  界",
                kind: Kind::Removed,
                changes: &[(4, 7)],
            },
            ReferenceLine {
                text: "+1 éa",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-14-27",
        source: "-1  界\n+1 é ",
        lines: &[
            ReferenceLine {
                text: "-1  界",
                kind: Kind::Removed,
                changes: &[(4, 7)],
            },
            ReferenceLine {
                text: "+1 é ",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-14-28",
        source: "-1  界\n+1 é_",
        lines: &[
            ReferenceLine {
                text: "-1  界",
                kind: Kind::Removed,
                changes: &[(4, 7)],
            },
            ReferenceLine {
                text: "+1 é_",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-14-29",
        source: "-1  界\n+1 é界",
        lines: &[
            ReferenceLine {
                text: "-1 界",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 é界",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-14-30",
        source: "-1  界\n+1 éé",
        lines: &[
            ReferenceLine {
                text: "-1  界",
                kind: Kind::Removed,
                changes: &[(4, 7)],
            },
            ReferenceLine {
                text: "+1 éé",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-15-0",
        source: "-1  é\n+1 ",
        lines: &[
            ReferenceLine {
                text: "-1  é",
                kind: Kind::Removed,
                changes: &[(4, 7)],
            },
            ReferenceLine {
                text: "+1 ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-15-1",
        source: "-1  é\n+1 a",
        lines: &[
            ReferenceLine {
                text: "-1  é",
                kind: Kind::Removed,
                changes: &[(4, 7)],
            },
            ReferenceLine {
                text: "+1 a",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-15-2",
        source: "-1  é\n+1  ",
        lines: &[
            ReferenceLine {
                text: "-1  é",
                kind: Kind::Removed,
                changes: &[(4, 7)],
            },
            ReferenceLine {
                text: "+1  ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-15-3",
        source: "-1  é\n+1 _",
        lines: &[
            ReferenceLine {
                text: "-1  é",
                kind: Kind::Removed,
                changes: &[(4, 7)],
            },
            ReferenceLine {
                text: "+1 _",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-15-4",
        source: "-1  é\n+1 界",
        lines: &[
            ReferenceLine {
                text: "-1  é",
                kind: Kind::Removed,
                changes: &[(4, 7)],
            },
            ReferenceLine {
                text: "+1 界",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-15-5",
        source: "-1  é\n+1 é",
        lines: &[
            ReferenceLine {
                text: "-1 é",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 é",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-15-6",
        source: "-1  é\n+1 aa",
        lines: &[
            ReferenceLine {
                text: "-1  é",
                kind: Kind::Removed,
                changes: &[(4, 7)],
            },
            ReferenceLine {
                text: "+1 aa",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-15-7",
        source: "-1  é\n+1 a ",
        lines: &[
            ReferenceLine {
                text: "-1  é",
                kind: Kind::Removed,
                changes: &[(4, 7)],
            },
            ReferenceLine {
                text: "+1 a ",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-15-8",
        source: "-1  é\n+1 a_",
        lines: &[
            ReferenceLine {
                text: "-1  é",
                kind: Kind::Removed,
                changes: &[(4, 7)],
            },
            ReferenceLine {
                text: "+1 a_",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-15-9",
        source: "-1  é\n+1 a界",
        lines: &[
            ReferenceLine {
                text: "-1  é",
                kind: Kind::Removed,
                changes: &[(4, 7)],
            },
            ReferenceLine {
                text: "+1 a界",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-15-10",
        source: "-1  é\n+1 aé",
        lines: &[
            ReferenceLine {
                text: "-1  é",
                kind: Kind::Removed,
                changes: &[(4, 5)],
            },
            ReferenceLine {
                text: "+1 aé",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-15-11",
        source: "-1  é\n+1  a",
        lines: &[
            ReferenceLine {
                text: "-1  é",
                kind: Kind::Removed,
                changes: &[(4, 7)],
            },
            ReferenceLine {
                text: "+1  a",
                kind: Kind::Added,
                changes: &[(4, 5)],
            },
        ],
    },
    Reference {
        name: "finite-15-12",
        source: "-1  é\n+1   ",
        lines: &[
            ReferenceLine {
                text: "-1  é",
                kind: Kind::Removed,
                changes: &[(4, 7)],
            },
            ReferenceLine {
                text: "+1   ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-15-13",
        source: "-1  é\n+1  _",
        lines: &[
            ReferenceLine {
                text: "-1  é",
                kind: Kind::Removed,
                changes: &[(4, 7)],
            },
            ReferenceLine {
                text: "+1  _",
                kind: Kind::Added,
                changes: &[(4, 5)],
            },
        ],
    },
    Reference {
        name: "finite-15-14",
        source: "-1  é\n+1  界",
        lines: &[
            ReferenceLine {
                text: "-1  é",
                kind: Kind::Removed,
                changes: &[(4, 7)],
            },
            ReferenceLine {
                text: "+1  界",
                kind: Kind::Added,
                changes: &[(4, 7)],
            },
        ],
    },
    Reference {
        name: "finite-15-15",
        source: "-1  é\n+1  é",
        lines: &[
            ReferenceLine {
                text: "-1  é",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1  é",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-15-16",
        source: "-1  é\n+1 _a",
        lines: &[
            ReferenceLine {
                text: "-1  é",
                kind: Kind::Removed,
                changes: &[(4, 7)],
            },
            ReferenceLine {
                text: "+1 _a",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-15-17",
        source: "-1  é\n+1 _ ",
        lines: &[
            ReferenceLine {
                text: "-1  é",
                kind: Kind::Removed,
                changes: &[(4, 7)],
            },
            ReferenceLine {
                text: "+1 _ ",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-15-18",
        source: "-1  é\n+1 __",
        lines: &[
            ReferenceLine {
                text: "-1  é",
                kind: Kind::Removed,
                changes: &[(4, 7)],
            },
            ReferenceLine {
                text: "+1 __",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-15-19",
        source: "-1  é\n+1 _界",
        lines: &[
            ReferenceLine {
                text: "-1  é",
                kind: Kind::Removed,
                changes: &[(4, 7)],
            },
            ReferenceLine {
                text: "+1 _界",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-15-20",
        source: "-1  é\n+1 _é",
        lines: &[
            ReferenceLine {
                text: "-1  é",
                kind: Kind::Removed,
                changes: &[(4, 5)],
            },
            ReferenceLine {
                text: "+1 _é",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-15-21",
        source: "-1  é\n+1 界a",
        lines: &[
            ReferenceLine {
                text: "-1  é",
                kind: Kind::Removed,
                changes: &[(4, 7)],
            },
            ReferenceLine {
                text: "+1 界a",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-15-22",
        source: "-1  é\n+1 界 ",
        lines: &[
            ReferenceLine {
                text: "-1  é",
                kind: Kind::Removed,
                changes: &[(4, 7)],
            },
            ReferenceLine {
                text: "+1 界 ",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-15-23",
        source: "-1  é\n+1 界_",
        lines: &[
            ReferenceLine {
                text: "-1  é",
                kind: Kind::Removed,
                changes: &[(4, 7)],
            },
            ReferenceLine {
                text: "+1 界_",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-15-24",
        source: "-1  é\n+1 界界",
        lines: &[
            ReferenceLine {
                text: "-1  é",
                kind: Kind::Removed,
                changes: &[(4, 7)],
            },
            ReferenceLine {
                text: "+1 界界",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-15-25",
        source: "-1  é\n+1 界é",
        lines: &[
            ReferenceLine {
                text: "-1 é",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 界é",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-15-26",
        source: "-1  é\n+1 éa",
        lines: &[
            ReferenceLine {
                text: "-1 é",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 éa",
                kind: Kind::Added,
                changes: &[(6, 7)],
            },
        ],
    },
    Reference {
        name: "finite-15-27",
        source: "-1  é\n+1 é ",
        lines: &[
            ReferenceLine {
                text: "-1 é ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 é ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-15-28",
        source: "-1  é\n+1 é_",
        lines: &[
            ReferenceLine {
                text: "-1 é",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 é_",
                kind: Kind::Added,
                changes: &[(6, 7)],
            },
        ],
    },
    Reference {
        name: "finite-15-29",
        source: "-1  é\n+1 é界",
        lines: &[
            ReferenceLine {
                text: "-1 é",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 é界",
                kind: Kind::Added,
                changes: &[(6, 9)],
            },
        ],
    },
    Reference {
        name: "finite-15-30",
        source: "-1  é\n+1 éé",
        lines: &[
            ReferenceLine {
                text: "-1 é",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 éé",
                kind: Kind::Added,
                changes: &[(6, 9)],
            },
        ],
    },
    Reference {
        name: "finite-16-0",
        source: "-1 _a\n+1 ",
        lines: &[
            ReferenceLine {
                text: "-1 _a",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-16-1",
        source: "-1 _a\n+1 a",
        lines: &[
            ReferenceLine {
                text: "-1 _a",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 a",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-16-2",
        source: "-1 _a\n+1  ",
        lines: &[
            ReferenceLine {
                text: "-1 _a",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1  ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-16-3",
        source: "-1 _a\n+1 _",
        lines: &[
            ReferenceLine {
                text: "-1 _a",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 _",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-16-4",
        source: "-1 _a\n+1 界",
        lines: &[
            ReferenceLine {
                text: "-1 _a",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 界",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-16-5",
        source: "-1 _a\n+1 é",
        lines: &[
            ReferenceLine {
                text: "-1 _a",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 é",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-16-6",
        source: "-1 _a\n+1 aa",
        lines: &[
            ReferenceLine {
                text: "-1 _a",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 aa",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-16-7",
        source: "-1 _a\n+1 a ",
        lines: &[
            ReferenceLine {
                text: "-1 _a",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 a ",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-16-8",
        source: "-1 _a\n+1 a_",
        lines: &[
            ReferenceLine {
                text: "-1 _a",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 a_",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-16-9",
        source: "-1 _a\n+1 a界",
        lines: &[
            ReferenceLine {
                text: "-1 _a",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 a界",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-16-10",
        source: "-1 _a\n+1 aé",
        lines: &[
            ReferenceLine {
                text: "-1 _a",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 aé",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-16-11",
        source: "-1 _a\n+1  a",
        lines: &[
            ReferenceLine {
                text: "-1 _a",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1  a",
                kind: Kind::Added,
                changes: &[(4, 5)],
            },
        ],
    },
    Reference {
        name: "finite-16-12",
        source: "-1 _a\n+1   ",
        lines: &[
            ReferenceLine {
                text: "-1 _a",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1   ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-16-13",
        source: "-1 _a\n+1  _",
        lines: &[
            ReferenceLine {
                text: "-1 _a",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1  _",
                kind: Kind::Added,
                changes: &[(4, 5)],
            },
        ],
    },
    Reference {
        name: "finite-16-14",
        source: "-1 _a\n+1  界",
        lines: &[
            ReferenceLine {
                text: "-1 _a",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1  界",
                kind: Kind::Added,
                changes: &[(4, 7)],
            },
        ],
    },
    Reference {
        name: "finite-16-15",
        source: "-1 _a\n+1  é",
        lines: &[
            ReferenceLine {
                text: "-1 _a",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1  é",
                kind: Kind::Added,
                changes: &[(4, 7)],
            },
        ],
    },
    Reference {
        name: "finite-16-16",
        source: "-1 _a\n+1 _a",
        lines: &[
            ReferenceLine {
                text: "-1 _a",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 _a",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-16-17",
        source: "-1 _a\n+1 _ ",
        lines: &[
            ReferenceLine {
                text: "-1 _a",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 _ ",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-16-18",
        source: "-1 _a\n+1 __",
        lines: &[
            ReferenceLine {
                text: "-1 _a",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 __",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-16-19",
        source: "-1 _a\n+1 _界",
        lines: &[
            ReferenceLine {
                text: "-1 _a",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 _界",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-16-20",
        source: "-1 _a\n+1 _é",
        lines: &[
            ReferenceLine {
                text: "-1 _a",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 _é",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-16-21",
        source: "-1 _a\n+1 界a",
        lines: &[
            ReferenceLine {
                text: "-1 _a",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 界a",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-16-22",
        source: "-1 _a\n+1 界 ",
        lines: &[
            ReferenceLine {
                text: "-1 _a",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 界 ",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-16-23",
        source: "-1 _a\n+1 界_",
        lines: &[
            ReferenceLine {
                text: "-1 _a",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 界_",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-16-24",
        source: "-1 _a\n+1 界界",
        lines: &[
            ReferenceLine {
                text: "-1 _a",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 界界",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-16-25",
        source: "-1 _a\n+1 界é",
        lines: &[
            ReferenceLine {
                text: "-1 _a",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 界é",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-16-26",
        source: "-1 _a\n+1 éa",
        lines: &[
            ReferenceLine {
                text: "-1 _a",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 éa",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-16-27",
        source: "-1 _a\n+1 é ",
        lines: &[
            ReferenceLine {
                text: "-1 _a",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 é ",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-16-28",
        source: "-1 _a\n+1 é_",
        lines: &[
            ReferenceLine {
                text: "-1 _a",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 é_",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-16-29",
        source: "-1 _a\n+1 é界",
        lines: &[
            ReferenceLine {
                text: "-1 _a",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 é界",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-16-30",
        source: "-1 _a\n+1 éé",
        lines: &[
            ReferenceLine {
                text: "-1 _a",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 éé",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-17-0",
        source: "-1 _ \n+1 ",
        lines: &[
            ReferenceLine {
                text: "-1 _ ",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-17-1",
        source: "-1 _ \n+1 a",
        lines: &[
            ReferenceLine {
                text: "-1 _ ",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 a",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-17-2",
        source: "-1 _ \n+1  ",
        lines: &[
            ReferenceLine {
                text: "-1 _ ",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1  ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-17-3",
        source: "-1 _ \n+1 _",
        lines: &[
            ReferenceLine {
                text: "-1 _",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 _",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-17-4",
        source: "-1 _ \n+1 界",
        lines: &[
            ReferenceLine {
                text: "-1 _ ",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 界",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-17-5",
        source: "-1 _ \n+1 é",
        lines: &[
            ReferenceLine {
                text: "-1 _ ",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 é",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-17-6",
        source: "-1 _ \n+1 aa",
        lines: &[
            ReferenceLine {
                text: "-1 _ ",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 aa",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-17-7",
        source: "-1 _ \n+1 a ",
        lines: &[
            ReferenceLine {
                text: "-1 _ ",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 a ",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-17-8",
        source: "-1 _ \n+1 a_",
        lines: &[
            ReferenceLine {
                text: "-1 _ ",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 a_",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-17-9",
        source: "-1 _ \n+1 a界",
        lines: &[
            ReferenceLine {
                text: "-1 _ ",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 a界",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-17-10",
        source: "-1 _ \n+1 aé",
        lines: &[
            ReferenceLine {
                text: "-1 _ ",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 aé",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-17-11",
        source: "-1 _ \n+1  a",
        lines: &[
            ReferenceLine {
                text: "-1 _ ",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1  a",
                kind: Kind::Added,
                changes: &[(4, 5)],
            },
        ],
    },
    Reference {
        name: "finite-17-12",
        source: "-1 _ \n+1   ",
        lines: &[
            ReferenceLine {
                text: "-1 _ ",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1   ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-17-13",
        source: "-1 _ \n+1  _",
        lines: &[
            ReferenceLine {
                text: "-1  _",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1  _",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-17-14",
        source: "-1 _ \n+1  界",
        lines: &[
            ReferenceLine {
                text: "-1 _ ",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1  界",
                kind: Kind::Added,
                changes: &[(4, 7)],
            },
        ],
    },
    Reference {
        name: "finite-17-15",
        source: "-1 _ \n+1  é",
        lines: &[
            ReferenceLine {
                text: "-1 _ ",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1  é",
                kind: Kind::Added,
                changes: &[(4, 7)],
            },
        ],
    },
    Reference {
        name: "finite-17-16",
        source: "-1 _ \n+1 _a",
        lines: &[
            ReferenceLine {
                text: "-1 _ ",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 _a",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-17-17",
        source: "-1 _ \n+1 _ ",
        lines: &[
            ReferenceLine {
                text: "-1 _ ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 _ ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-17-18",
        source: "-1 _ \n+1 __",
        lines: &[
            ReferenceLine {
                text: "-1 _ ",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 __",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-17-19",
        source: "-1 _ \n+1 _界",
        lines: &[
            ReferenceLine {
                text: "-1 _",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 _界",
                kind: Kind::Added,
                changes: &[(4, 7)],
            },
        ],
    },
    Reference {
        name: "finite-17-20",
        source: "-1 _ \n+1 _é",
        lines: &[
            ReferenceLine {
                text: "-1 _ ",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 _é",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-17-21",
        source: "-1 _ \n+1 界a",
        lines: &[
            ReferenceLine {
                text: "-1 _ ",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 界a",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-17-22",
        source: "-1 _ \n+1 界 ",
        lines: &[
            ReferenceLine {
                text: "-1 _ ",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 界 ",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-17-23",
        source: "-1 _ \n+1 界_",
        lines: &[
            ReferenceLine {
                text: "-1 _",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 界_",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-17-24",
        source: "-1 _ \n+1 界界",
        lines: &[
            ReferenceLine {
                text: "-1 _ ",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 界界",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-17-25",
        source: "-1 _ \n+1 界é",
        lines: &[
            ReferenceLine {
                text: "-1 _ ",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 界é",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-17-26",
        source: "-1 _ \n+1 éa",
        lines: &[
            ReferenceLine {
                text: "-1 _ ",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 éa",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-17-27",
        source: "-1 _ \n+1 é ",
        lines: &[
            ReferenceLine {
                text: "-1 _ ",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 é ",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-17-28",
        source: "-1 _ \n+1 é_",
        lines: &[
            ReferenceLine {
                text: "-1 _",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 é_",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-17-29",
        source: "-1 _ \n+1 é界",
        lines: &[
            ReferenceLine {
                text: "-1 _ ",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 é界",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-17-30",
        source: "-1 _ \n+1 éé",
        lines: &[
            ReferenceLine {
                text: "-1 _ ",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 éé",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-18-0",
        source: "-1 __\n+1 ",
        lines: &[
            ReferenceLine {
                text: "-1 __",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-18-1",
        source: "-1 __\n+1 a",
        lines: &[
            ReferenceLine {
                text: "-1 __",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 a",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-18-2",
        source: "-1 __\n+1  ",
        lines: &[
            ReferenceLine {
                text: "-1 __",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1  ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-18-3",
        source: "-1 __\n+1 _",
        lines: &[
            ReferenceLine {
                text: "-1 __",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 _",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-18-4",
        source: "-1 __\n+1 界",
        lines: &[
            ReferenceLine {
                text: "-1 __",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 界",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-18-5",
        source: "-1 __\n+1 é",
        lines: &[
            ReferenceLine {
                text: "-1 __",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 é",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-18-6",
        source: "-1 __\n+1 aa",
        lines: &[
            ReferenceLine {
                text: "-1 __",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 aa",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-18-7",
        source: "-1 __\n+1 a ",
        lines: &[
            ReferenceLine {
                text: "-1 __",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 a ",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-18-8",
        source: "-1 __\n+1 a_",
        lines: &[
            ReferenceLine {
                text: "-1 __",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 a_",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-18-9",
        source: "-1 __\n+1 a界",
        lines: &[
            ReferenceLine {
                text: "-1 __",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 a界",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-18-10",
        source: "-1 __\n+1 aé",
        lines: &[
            ReferenceLine {
                text: "-1 __",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 aé",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-18-11",
        source: "-1 __\n+1  a",
        lines: &[
            ReferenceLine {
                text: "-1 __",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1  a",
                kind: Kind::Added,
                changes: &[(4, 5)],
            },
        ],
    },
    Reference {
        name: "finite-18-12",
        source: "-1 __\n+1   ",
        lines: &[
            ReferenceLine {
                text: "-1 __",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1   ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-18-13",
        source: "-1 __\n+1  _",
        lines: &[
            ReferenceLine {
                text: "-1 __",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1  _",
                kind: Kind::Added,
                changes: &[(4, 5)],
            },
        ],
    },
    Reference {
        name: "finite-18-14",
        source: "-1 __\n+1  界",
        lines: &[
            ReferenceLine {
                text: "-1 __",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1  界",
                kind: Kind::Added,
                changes: &[(4, 7)],
            },
        ],
    },
    Reference {
        name: "finite-18-15",
        source: "-1 __\n+1  é",
        lines: &[
            ReferenceLine {
                text: "-1 __",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1  é",
                kind: Kind::Added,
                changes: &[(4, 7)],
            },
        ],
    },
    Reference {
        name: "finite-18-16",
        source: "-1 __\n+1 _a",
        lines: &[
            ReferenceLine {
                text: "-1 __",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 _a",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-18-17",
        source: "-1 __\n+1 _ ",
        lines: &[
            ReferenceLine {
                text: "-1 __",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 _ ",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-18-18",
        source: "-1 __\n+1 __",
        lines: &[
            ReferenceLine {
                text: "-1 __",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 __",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-18-19",
        source: "-1 __\n+1 _界",
        lines: &[
            ReferenceLine {
                text: "-1 __",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 _界",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-18-20",
        source: "-1 __\n+1 _é",
        lines: &[
            ReferenceLine {
                text: "-1 __",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 _é",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-18-21",
        source: "-1 __\n+1 界a",
        lines: &[
            ReferenceLine {
                text: "-1 __",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 界a",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-18-22",
        source: "-1 __\n+1 界 ",
        lines: &[
            ReferenceLine {
                text: "-1 __",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 界 ",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-18-23",
        source: "-1 __\n+1 界_",
        lines: &[
            ReferenceLine {
                text: "-1 __",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 界_",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-18-24",
        source: "-1 __\n+1 界界",
        lines: &[
            ReferenceLine {
                text: "-1 __",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 界界",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-18-25",
        source: "-1 __\n+1 界é",
        lines: &[
            ReferenceLine {
                text: "-1 __",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 界é",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-18-26",
        source: "-1 __\n+1 éa",
        lines: &[
            ReferenceLine {
                text: "-1 __",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 éa",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-18-27",
        source: "-1 __\n+1 é ",
        lines: &[
            ReferenceLine {
                text: "-1 __",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 é ",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-18-28",
        source: "-1 __\n+1 é_",
        lines: &[
            ReferenceLine {
                text: "-1 __",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 é_",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-18-29",
        source: "-1 __\n+1 é界",
        lines: &[
            ReferenceLine {
                text: "-1 __",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 é界",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-18-30",
        source: "-1 __\n+1 éé",
        lines: &[
            ReferenceLine {
                text: "-1 __",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 éé",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-19-0",
        source: "-1 _界\n+1 ",
        lines: &[
            ReferenceLine {
                text: "-1 _界",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-19-1",
        source: "-1 _界\n+1 a",
        lines: &[
            ReferenceLine {
                text: "-1 _界",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 a",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-19-2",
        source: "-1 _界\n+1  ",
        lines: &[
            ReferenceLine {
                text: "-1 _界",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1  ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-19-3",
        source: "-1 _界\n+1 _",
        lines: &[
            ReferenceLine {
                text: "-1 _界",
                kind: Kind::Removed,
                changes: &[(4, 7)],
            },
            ReferenceLine {
                text: "+1 _",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-19-4",
        source: "-1 _界\n+1 界",
        lines: &[
            ReferenceLine {
                text: "-1 _界",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1 界",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-19-5",
        source: "-1 _界\n+1 é",
        lines: &[
            ReferenceLine {
                text: "-1 _界",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 é",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-19-6",
        source: "-1 _界\n+1 aa",
        lines: &[
            ReferenceLine {
                text: "-1 _界",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 aa",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-19-7",
        source: "-1 _界\n+1 a ",
        lines: &[
            ReferenceLine {
                text: "-1 _界",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 a ",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-19-8",
        source: "-1 _界\n+1 a_",
        lines: &[
            ReferenceLine {
                text: "-1 _界",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 a_",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-19-9",
        source: "-1 _界\n+1 a界",
        lines: &[
            ReferenceLine {
                text: "-1 _界",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1 a界",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-19-10",
        source: "-1 _界\n+1 aé",
        lines: &[
            ReferenceLine {
                text: "-1 _界",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 aé",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-19-11",
        source: "-1 _界\n+1  a",
        lines: &[
            ReferenceLine {
                text: "-1 _界",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1  a",
                kind: Kind::Added,
                changes: &[(4, 5)],
            },
        ],
    },
    Reference {
        name: "finite-19-12",
        source: "-1 _界\n+1   ",
        lines: &[
            ReferenceLine {
                text: "-1 _界",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1   ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-19-13",
        source: "-1 _界\n+1  _",
        lines: &[
            ReferenceLine {
                text: "-1  _界",
                kind: Kind::Removed,
                changes: &[(5, 8)],
            },
            ReferenceLine {
                text: "+1  _",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-19-14",
        source: "-1 _界\n+1  界",
        lines: &[
            ReferenceLine {
                text: "-1 _ 界",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1  界",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-19-15",
        source: "-1 _界\n+1  é",
        lines: &[
            ReferenceLine {
                text: "-1 _界",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1  é",
                kind: Kind::Added,
                changes: &[(4, 7)],
            },
        ],
    },
    Reference {
        name: "finite-19-16",
        source: "-1 _界\n+1 _a",
        lines: &[
            ReferenceLine {
                text: "-1 _界",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 _a",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-19-17",
        source: "-1 _界\n+1 _ ",
        lines: &[
            ReferenceLine {
                text: "-1 _ 界",
                kind: Kind::Removed,
                changes: &[(5, 8)],
            },
            ReferenceLine {
                text: "+1 _ ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-19-18",
        source: "-1 _界\n+1 __",
        lines: &[
            ReferenceLine {
                text: "-1 _界",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 __",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-19-19",
        source: "-1 _界\n+1 _界",
        lines: &[
            ReferenceLine {
                text: "-1 _界",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 _界",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-19-20",
        source: "-1 _界\n+1 _é",
        lines: &[
            ReferenceLine {
                text: "-1 _界",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 _é",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-19-21",
        source: "-1 _界\n+1 界a",
        lines: &[
            ReferenceLine {
                text: "-1 _界",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1 界a",
                kind: Kind::Added,
                changes: &[(6, 7)],
            },
        ],
    },
    Reference {
        name: "finite-19-22",
        source: "-1 _界\n+1 界 ",
        lines: &[
            ReferenceLine {
                text: "-1 _界 ",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1 界 ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-19-23",
        source: "-1 _界\n+1 界_",
        lines: &[
            ReferenceLine {
                text: "-1 _界",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1 界_",
                kind: Kind::Added,
                changes: &[(6, 7)],
            },
        ],
    },
    Reference {
        name: "finite-19-24",
        source: "-1 _界\n+1 界界",
        lines: &[
            ReferenceLine {
                text: "-1 _界",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1 界界",
                kind: Kind::Added,
                changes: &[(6, 9)],
            },
        ],
    },
    Reference {
        name: "finite-19-25",
        source: "-1 _界\n+1 界é",
        lines: &[
            ReferenceLine {
                text: "-1 _界",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1 界é",
                kind: Kind::Added,
                changes: &[(6, 9)],
            },
        ],
    },
    Reference {
        name: "finite-19-26",
        source: "-1 _界\n+1 éa",
        lines: &[
            ReferenceLine {
                text: "-1 _界",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 éa",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-19-27",
        source: "-1 _界\n+1 é ",
        lines: &[
            ReferenceLine {
                text: "-1 _界",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 é ",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-19-28",
        source: "-1 _界\n+1 é_",
        lines: &[
            ReferenceLine {
                text: "-1 _界",
                kind: Kind::Removed,
                changes: &[(4, 7)],
            },
            ReferenceLine {
                text: "+1 é_",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-19-29",
        source: "-1 _界\n+1 é界",
        lines: &[
            ReferenceLine {
                text: "-1 _界",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1 é界",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-19-30",
        source: "-1 _界\n+1 éé",
        lines: &[
            ReferenceLine {
                text: "-1 _界",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 éé",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-20-0",
        source: "-1 _é\n+1 ",
        lines: &[
            ReferenceLine {
                text: "-1 _é",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-20-1",
        source: "-1 _é\n+1 a",
        lines: &[
            ReferenceLine {
                text: "-1 _é",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 a",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-20-2",
        source: "-1 _é\n+1  ",
        lines: &[
            ReferenceLine {
                text: "-1 _é",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1  ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-20-3",
        source: "-1 _é\n+1 _",
        lines: &[
            ReferenceLine {
                text: "-1 _é",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 _",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-20-4",
        source: "-1 _é\n+1 界",
        lines: &[
            ReferenceLine {
                text: "-1 _é",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 界",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-20-5",
        source: "-1 _é\n+1 é",
        lines: &[
            ReferenceLine {
                text: "-1 _é",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 é",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-20-6",
        source: "-1 _é\n+1 aa",
        lines: &[
            ReferenceLine {
                text: "-1 _é",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 aa",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-20-7",
        source: "-1 _é\n+1 a ",
        lines: &[
            ReferenceLine {
                text: "-1 _é",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 a ",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-20-8",
        source: "-1 _é\n+1 a_",
        lines: &[
            ReferenceLine {
                text: "-1 _é",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 a_",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-20-9",
        source: "-1 _é\n+1 a界",
        lines: &[
            ReferenceLine {
                text: "-1 _é",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 a界",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-20-10",
        source: "-1 _é\n+1 aé",
        lines: &[
            ReferenceLine {
                text: "-1 _é",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 aé",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-20-11",
        source: "-1 _é\n+1  a",
        lines: &[
            ReferenceLine {
                text: "-1 _é",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1  a",
                kind: Kind::Added,
                changes: &[(4, 5)],
            },
        ],
    },
    Reference {
        name: "finite-20-12",
        source: "-1 _é\n+1   ",
        lines: &[
            ReferenceLine {
                text: "-1 _é",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1   ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-20-13",
        source: "-1 _é\n+1  _",
        lines: &[
            ReferenceLine {
                text: "-1 _é",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1  _",
                kind: Kind::Added,
                changes: &[(4, 5)],
            },
        ],
    },
    Reference {
        name: "finite-20-14",
        source: "-1 _é\n+1  界",
        lines: &[
            ReferenceLine {
                text: "-1 _é",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1  界",
                kind: Kind::Added,
                changes: &[(4, 7)],
            },
        ],
    },
    Reference {
        name: "finite-20-15",
        source: "-1 _é\n+1  é",
        lines: &[
            ReferenceLine {
                text: "-1 _é",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1  é",
                kind: Kind::Added,
                changes: &[(4, 5)],
            },
        ],
    },
    Reference {
        name: "finite-20-16",
        source: "-1 _é\n+1 _a",
        lines: &[
            ReferenceLine {
                text: "-1 _é",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 _a",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-20-17",
        source: "-1 _é\n+1 _ ",
        lines: &[
            ReferenceLine {
                text: "-1 _é",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 _ ",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-20-18",
        source: "-1 _é\n+1 __",
        lines: &[
            ReferenceLine {
                text: "-1 _é",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 __",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-20-19",
        source: "-1 _é\n+1 _界",
        lines: &[
            ReferenceLine {
                text: "-1 _é",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 _界",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-20-20",
        source: "-1 _é\n+1 _é",
        lines: &[
            ReferenceLine {
                text: "-1 _é",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 _é",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-20-21",
        source: "-1 _é\n+1 界a",
        lines: &[
            ReferenceLine {
                text: "-1 _é",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 界a",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-20-22",
        source: "-1 _é\n+1 界 ",
        lines: &[
            ReferenceLine {
                text: "-1 _é",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 界 ",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-20-23",
        source: "-1 _é\n+1 界_",
        lines: &[
            ReferenceLine {
                text: "-1 _é",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 界_",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-20-24",
        source: "-1 _é\n+1 界界",
        lines: &[
            ReferenceLine {
                text: "-1 _é",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 界界",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-20-25",
        source: "-1 _é\n+1 界é",
        lines: &[
            ReferenceLine {
                text: "-1 _é",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 界é",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-20-26",
        source: "-1 _é\n+1 éa",
        lines: &[
            ReferenceLine {
                text: "-1 _é",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 éa",
                kind: Kind::Added,
                changes: &[(3, 4), (6, 7)],
            },
        ],
    },
    Reference {
        name: "finite-20-27",
        source: "-1 _é\n+1 é ",
        lines: &[
            ReferenceLine {
                text: "-1 _é ",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 é ",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-20-28",
        source: "-1 _é\n+1 é_",
        lines: &[
            ReferenceLine {
                text: "-1 _é",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 é_",
                kind: Kind::Added,
                changes: &[(3, 4), (6, 7)],
            },
        ],
    },
    Reference {
        name: "finite-20-29",
        source: "-1 _é\n+1 é界",
        lines: &[
            ReferenceLine {
                text: "-1 _é",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 é界",
                kind: Kind::Added,
                changes: &[(3, 4), (6, 9)],
            },
        ],
    },
    Reference {
        name: "finite-20-30",
        source: "-1 _é\n+1 éé",
        lines: &[
            ReferenceLine {
                text: "-1 _é",
                kind: Kind::Removed,
                changes: &[(3, 5)],
            },
            ReferenceLine {
                text: "+1 éé",
                kind: Kind::Added,
                changes: &[(3, 4), (6, 9)],
            },
        ],
    },
    Reference {
        name: "finite-21-0",
        source: "-1 界a\n+1 ",
        lines: &[
            ReferenceLine {
                text: "-1 界a",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-21-1",
        source: "-1 界a\n+1 a",
        lines: &[
            ReferenceLine {
                text: "-1 界a",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 a",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-21-2",
        source: "-1 界a\n+1  ",
        lines: &[
            ReferenceLine {
                text: "-1 界a",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1  ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-21-3",
        source: "-1 界a\n+1 _",
        lines: &[
            ReferenceLine {
                text: "-1 界a",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 _",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-21-4",
        source: "-1 界a\n+1 界",
        lines: &[
            ReferenceLine {
                text: "-1 界a",
                kind: Kind::Removed,
                changes: &[(6, 7)],
            },
            ReferenceLine {
                text: "+1 界",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-21-5",
        source: "-1 界a\n+1 é",
        lines: &[
            ReferenceLine {
                text: "-1 界a",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 é",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-21-6",
        source: "-1 界a\n+1 aa",
        lines: &[
            ReferenceLine {
                text: "-1 界a",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 aa",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-21-7",
        source: "-1 界a\n+1 a ",
        lines: &[
            ReferenceLine {
                text: "-1 界a ",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 a ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-21-8",
        source: "-1 界a\n+1 a_",
        lines: &[
            ReferenceLine {
                text: "-1 界a",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 a_",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-21-9",
        source: "-1 界a\n+1 a界",
        lines: &[
            ReferenceLine {
                text: "-1 界a",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 a界",
                kind: Kind::Added,
                changes: &[(4, 7)],
            },
        ],
    },
    Reference {
        name: "finite-21-10",
        source: "-1 界a\n+1 aé",
        lines: &[
            ReferenceLine {
                text: "-1 界a",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 aé",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-21-11",
        source: "-1 界a\n+1  a",
        lines: &[
            ReferenceLine {
                text: "-1 界 a",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1  a",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-21-12",
        source: "-1 界a\n+1   ",
        lines: &[
            ReferenceLine {
                text: "-1 界a",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1   ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-21-13",
        source: "-1 界a\n+1  _",
        lines: &[
            ReferenceLine {
                text: "-1 界a",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1  _",
                kind: Kind::Added,
                changes: &[(4, 5)],
            },
        ],
    },
    Reference {
        name: "finite-21-14",
        source: "-1 界a\n+1  界",
        lines: &[
            ReferenceLine {
                text: "-1  界a",
                kind: Kind::Removed,
                changes: &[(7, 8)],
            },
            ReferenceLine {
                text: "+1  界",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-21-15",
        source: "-1 界a\n+1  é",
        lines: &[
            ReferenceLine {
                text: "-1 界a",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1  é",
                kind: Kind::Added,
                changes: &[(4, 7)],
            },
        ],
    },
    Reference {
        name: "finite-21-16",
        source: "-1 界a\n+1 _a",
        lines: &[
            ReferenceLine {
                text: "-1 界a",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 _a",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-21-17",
        source: "-1 界a\n+1 _ ",
        lines: &[
            ReferenceLine {
                text: "-1 界a",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 _ ",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-21-18",
        source: "-1 界a\n+1 __",
        lines: &[
            ReferenceLine {
                text: "-1 界a",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 __",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-21-19",
        source: "-1 界a\n+1 _界",
        lines: &[
            ReferenceLine {
                text: "-1 界a",
                kind: Kind::Removed,
                changes: &[(6, 7)],
            },
            ReferenceLine {
                text: "+1 _界",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-21-20",
        source: "-1 界a\n+1 _é",
        lines: &[
            ReferenceLine {
                text: "-1 界a",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 _é",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-21-21",
        source: "-1 界a\n+1 界a",
        lines: &[
            ReferenceLine {
                text: "-1 界a",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 界a",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-21-22",
        source: "-1 界a\n+1 界 ",
        lines: &[
            ReferenceLine {
                text: "-1 界 a",
                kind: Kind::Removed,
                changes: &[(7, 8)],
            },
            ReferenceLine {
                text: "+1 界 ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-21-23",
        source: "-1 界a\n+1 界_",
        lines: &[
            ReferenceLine {
                text: "-1 界a",
                kind: Kind::Removed,
                changes: &[(6, 7)],
            },
            ReferenceLine {
                text: "+1 界_",
                kind: Kind::Added,
                changes: &[(6, 7)],
            },
        ],
    },
    Reference {
        name: "finite-21-24",
        source: "-1 界a\n+1 界界",
        lines: &[
            ReferenceLine {
                text: "-1 界a",
                kind: Kind::Removed,
                changes: &[(6, 7)],
            },
            ReferenceLine {
                text: "+1 界界",
                kind: Kind::Added,
                changes: &[(6, 9)],
            },
        ],
    },
    Reference {
        name: "finite-21-25",
        source: "-1 界a\n+1 界é",
        lines: &[
            ReferenceLine {
                text: "-1 界a",
                kind: Kind::Removed,
                changes: &[(6, 7)],
            },
            ReferenceLine {
                text: "+1 界é",
                kind: Kind::Added,
                changes: &[(6, 9)],
            },
        ],
    },
    Reference {
        name: "finite-21-26",
        source: "-1 界a\n+1 éa",
        lines: &[
            ReferenceLine {
                text: "-1 界a",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 éa",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-21-27",
        source: "-1 界a\n+1 é ",
        lines: &[
            ReferenceLine {
                text: "-1 界a",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 é ",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-21-28",
        source: "-1 界a\n+1 é_",
        lines: &[
            ReferenceLine {
                text: "-1 界a",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 é_",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-21-29",
        source: "-1 界a\n+1 é界",
        lines: &[
            ReferenceLine {
                text: "-1 界a",
                kind: Kind::Removed,
                changes: &[(6, 7)],
            },
            ReferenceLine {
                text: "+1 é界",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-21-30",
        source: "-1 界a\n+1 éé",
        lines: &[
            ReferenceLine {
                text: "-1 界a",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 éé",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-22-0",
        source: "-1 界 \n+1 ",
        lines: &[
            ReferenceLine {
                text: "-1 界 ",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-22-1",
        source: "-1 界 \n+1 a",
        lines: &[
            ReferenceLine {
                text: "-1 界 ",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 a",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-22-2",
        source: "-1 界 \n+1  ",
        lines: &[
            ReferenceLine {
                text: "-1 界 ",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1  ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-22-3",
        source: "-1 界 \n+1 _",
        lines: &[
            ReferenceLine {
                text: "-1 界 ",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 _",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-22-4",
        source: "-1 界 \n+1 界",
        lines: &[
            ReferenceLine {
                text: "-1 界",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 界",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-22-5",
        source: "-1 界 \n+1 é",
        lines: &[
            ReferenceLine {
                text: "-1 界 ",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 é",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-22-6",
        source: "-1 界 \n+1 aa",
        lines: &[
            ReferenceLine {
                text: "-1 界 ",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 aa",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-22-7",
        source: "-1 界 \n+1 a ",
        lines: &[
            ReferenceLine {
                text: "-1 界 ",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 a ",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-22-8",
        source: "-1 界 \n+1 a_",
        lines: &[
            ReferenceLine {
                text: "-1 界 ",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 a_",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-22-9",
        source: "-1 界 \n+1 a界",
        lines: &[
            ReferenceLine {
                text: "-1 界",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 a界",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-22-10",
        source: "-1 界 \n+1 aé",
        lines: &[
            ReferenceLine {
                text: "-1 界 ",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 aé",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-22-11",
        source: "-1 界 \n+1  a",
        lines: &[
            ReferenceLine {
                text: "-1 界 ",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1  a",
                kind: Kind::Added,
                changes: &[(4, 5)],
            },
        ],
    },
    Reference {
        name: "finite-22-12",
        source: "-1 界 \n+1   ",
        lines: &[
            ReferenceLine {
                text: "-1 界 ",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1   ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-22-13",
        source: "-1 界 \n+1  _",
        lines: &[
            ReferenceLine {
                text: "-1 界 ",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1  _",
                kind: Kind::Added,
                changes: &[(4, 5)],
            },
        ],
    },
    Reference {
        name: "finite-22-14",
        source: "-1 界 \n+1  界",
        lines: &[
            ReferenceLine {
                text: "-1  界",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1  界",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-22-15",
        source: "-1 界 \n+1  é",
        lines: &[
            ReferenceLine {
                text: "-1 界 ",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1  é",
                kind: Kind::Added,
                changes: &[(4, 7)],
            },
        ],
    },
    Reference {
        name: "finite-22-16",
        source: "-1 界 \n+1 _a",
        lines: &[
            ReferenceLine {
                text: "-1 界 ",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 _a",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-22-17",
        source: "-1 界 \n+1 _ ",
        lines: &[
            ReferenceLine {
                text: "-1 界 ",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 _ ",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-22-18",
        source: "-1 界 \n+1 __",
        lines: &[
            ReferenceLine {
                text: "-1 界 ",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 __",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-22-19",
        source: "-1 界 \n+1 _界",
        lines: &[
            ReferenceLine {
                text: "-1 界",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 _界",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-22-20",
        source: "-1 界 \n+1 _é",
        lines: &[
            ReferenceLine {
                text: "-1 界 ",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 _é",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-22-21",
        source: "-1 界 \n+1 界a",
        lines: &[
            ReferenceLine {
                text: "-1 界",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 界a",
                kind: Kind::Added,
                changes: &[(6, 7)],
            },
        ],
    },
    Reference {
        name: "finite-22-22",
        source: "-1 界 \n+1 界 ",
        lines: &[
            ReferenceLine {
                text: "-1 界 ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 界 ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-22-23",
        source: "-1 界 \n+1 界_",
        lines: &[
            ReferenceLine {
                text: "-1 界",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 界_",
                kind: Kind::Added,
                changes: &[(6, 7)],
            },
        ],
    },
    Reference {
        name: "finite-22-24",
        source: "-1 界 \n+1 界界",
        lines: &[
            ReferenceLine {
                text: "-1 界",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 界界",
                kind: Kind::Added,
                changes: &[(6, 9)],
            },
        ],
    },
    Reference {
        name: "finite-22-25",
        source: "-1 界 \n+1 界é",
        lines: &[
            ReferenceLine {
                text: "-1 界",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 界é",
                kind: Kind::Added,
                changes: &[(6, 9)],
            },
        ],
    },
    Reference {
        name: "finite-22-26",
        source: "-1 界 \n+1 éa",
        lines: &[
            ReferenceLine {
                text: "-1 界 ",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 éa",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-22-27",
        source: "-1 界 \n+1 é ",
        lines: &[
            ReferenceLine {
                text: "-1 界 ",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 é ",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-22-28",
        source: "-1 界 \n+1 é_",
        lines: &[
            ReferenceLine {
                text: "-1 界 ",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 é_",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-22-29",
        source: "-1 界 \n+1 é界",
        lines: &[
            ReferenceLine {
                text: "-1 界",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 é界",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-22-30",
        source: "-1 界 \n+1 éé",
        lines: &[
            ReferenceLine {
                text: "-1 界 ",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 éé",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-23-0",
        source: "-1 界_\n+1 ",
        lines: &[
            ReferenceLine {
                text: "-1 界_",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-23-1",
        source: "-1 界_\n+1 a",
        lines: &[
            ReferenceLine {
                text: "-1 界_",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 a",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-23-2",
        source: "-1 界_\n+1  ",
        lines: &[
            ReferenceLine {
                text: "-1 界_",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1  ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-23-3",
        source: "-1 界_\n+1 _",
        lines: &[
            ReferenceLine {
                text: "-1 界_",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 _",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-23-4",
        source: "-1 界_\n+1 界",
        lines: &[
            ReferenceLine {
                text: "-1 界_",
                kind: Kind::Removed,
                changes: &[(6, 7)],
            },
            ReferenceLine {
                text: "+1 界",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-23-5",
        source: "-1 界_\n+1 é",
        lines: &[
            ReferenceLine {
                text: "-1 界_",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 é",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-23-6",
        source: "-1 界_\n+1 aa",
        lines: &[
            ReferenceLine {
                text: "-1 界_",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 aa",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-23-7",
        source: "-1 界_\n+1 a ",
        lines: &[
            ReferenceLine {
                text: "-1 界_",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 a ",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-23-8",
        source: "-1 界_\n+1 a_",
        lines: &[
            ReferenceLine {
                text: "-1 界_",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 a_",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-23-9",
        source: "-1 界_\n+1 a界",
        lines: &[
            ReferenceLine {
                text: "-1 界_",
                kind: Kind::Removed,
                changes: &[(6, 7)],
            },
            ReferenceLine {
                text: "+1 a界",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-23-10",
        source: "-1 界_\n+1 aé",
        lines: &[
            ReferenceLine {
                text: "-1 界_",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 aé",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-23-11",
        source: "-1 界_\n+1  a",
        lines: &[
            ReferenceLine {
                text: "-1 界_",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1  a",
                kind: Kind::Added,
                changes: &[(4, 5)],
            },
        ],
    },
    Reference {
        name: "finite-23-12",
        source: "-1 界_\n+1   ",
        lines: &[
            ReferenceLine {
                text: "-1 界_",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1   ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-23-13",
        source: "-1 界_\n+1  _",
        lines: &[
            ReferenceLine {
                text: "-1 界 _",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1  _",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-23-14",
        source: "-1 界_\n+1  界",
        lines: &[
            ReferenceLine {
                text: "-1  界_",
                kind: Kind::Removed,
                changes: &[(7, 8)],
            },
            ReferenceLine {
                text: "+1  界",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-23-15",
        source: "-1 界_\n+1  é",
        lines: &[
            ReferenceLine {
                text: "-1 界_",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1  é",
                kind: Kind::Added,
                changes: &[(4, 7)],
            },
        ],
    },
    Reference {
        name: "finite-23-16",
        source: "-1 界_\n+1 _a",
        lines: &[
            ReferenceLine {
                text: "-1 界_",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 _a",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-23-17",
        source: "-1 界_\n+1 _ ",
        lines: &[
            ReferenceLine {
                text: "-1 界_ ",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 _ ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-23-18",
        source: "-1 界_\n+1 __",
        lines: &[
            ReferenceLine {
                text: "-1 界_",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 __",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-23-19",
        source: "-1 界_\n+1 _界",
        lines: &[
            ReferenceLine {
                text: "-1 界_",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 _界",
                kind: Kind::Added,
                changes: &[(4, 7)],
            },
        ],
    },
    Reference {
        name: "finite-23-20",
        source: "-1 界_\n+1 _é",
        lines: &[
            ReferenceLine {
                text: "-1 界_",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 _é",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-23-21",
        source: "-1 界_\n+1 界a",
        lines: &[
            ReferenceLine {
                text: "-1 界_",
                kind: Kind::Removed,
                changes: &[(6, 7)],
            },
            ReferenceLine {
                text: "+1 界a",
                kind: Kind::Added,
                changes: &[(6, 7)],
            },
        ],
    },
    Reference {
        name: "finite-23-22",
        source: "-1 界_\n+1 界 ",
        lines: &[
            ReferenceLine {
                text: "-1 界 _",
                kind: Kind::Removed,
                changes: &[(7, 8)],
            },
            ReferenceLine {
                text: "+1 界 ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-23-23",
        source: "-1 界_\n+1 界_",
        lines: &[
            ReferenceLine {
                text: "-1 界_",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 界_",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-23-24",
        source: "-1 界_\n+1 界界",
        lines: &[
            ReferenceLine {
                text: "-1 界_",
                kind: Kind::Removed,
                changes: &[(6, 7)],
            },
            ReferenceLine {
                text: "+1 界界",
                kind: Kind::Added,
                changes: &[(6, 9)],
            },
        ],
    },
    Reference {
        name: "finite-23-25",
        source: "-1 界_\n+1 界é",
        lines: &[
            ReferenceLine {
                text: "-1 界_",
                kind: Kind::Removed,
                changes: &[(6, 7)],
            },
            ReferenceLine {
                text: "+1 界é",
                kind: Kind::Added,
                changes: &[(6, 9)],
            },
        ],
    },
    Reference {
        name: "finite-23-26",
        source: "-1 界_\n+1 éa",
        lines: &[
            ReferenceLine {
                text: "-1 界_",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 éa",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-23-27",
        source: "-1 界_\n+1 é ",
        lines: &[
            ReferenceLine {
                text: "-1 界_",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 é ",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-23-28",
        source: "-1 界_\n+1 é_",
        lines: &[
            ReferenceLine {
                text: "-1 界_",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 é_",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-23-29",
        source: "-1 界_\n+1 é界",
        lines: &[
            ReferenceLine {
                text: "-1 界_",
                kind: Kind::Removed,
                changes: &[(6, 7)],
            },
            ReferenceLine {
                text: "+1 é界",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-23-30",
        source: "-1 界_\n+1 éé",
        lines: &[
            ReferenceLine {
                text: "-1 界_",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 éé",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-24-0",
        source: "-1 界界\n+1 ",
        lines: &[
            ReferenceLine {
                text: "-1 界界",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1 ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-24-1",
        source: "-1 界界\n+1 a",
        lines: &[
            ReferenceLine {
                text: "-1 界界",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1 a",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-24-2",
        source: "-1 界界\n+1  ",
        lines: &[
            ReferenceLine {
                text: "-1 界界",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1  ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-24-3",
        source: "-1 界界\n+1 _",
        lines: &[
            ReferenceLine {
                text: "-1 界界",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1 _",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-24-4",
        source: "-1 界界\n+1 界",
        lines: &[
            ReferenceLine {
                text: "-1 界界",
                kind: Kind::Removed,
                changes: &[(6, 9)],
            },
            ReferenceLine {
                text: "+1 界",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-24-5",
        source: "-1 界界\n+1 é",
        lines: &[
            ReferenceLine {
                text: "-1 界界",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1 é",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-24-6",
        source: "-1 界界\n+1 aa",
        lines: &[
            ReferenceLine {
                text: "-1 界界",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1 aa",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-24-7",
        source: "-1 界界\n+1 a ",
        lines: &[
            ReferenceLine {
                text: "-1 界界",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1 a ",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-24-8",
        source: "-1 界界\n+1 a_",
        lines: &[
            ReferenceLine {
                text: "-1 界界",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1 a_",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-24-9",
        source: "-1 界界\n+1 a界",
        lines: &[
            ReferenceLine {
                text: "-1 界界",
                kind: Kind::Removed,
                changes: &[(6, 9)],
            },
            ReferenceLine {
                text: "+1 a界",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-24-10",
        source: "-1 界界\n+1 aé",
        lines: &[
            ReferenceLine {
                text: "-1 界界",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1 aé",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-24-11",
        source: "-1 界界\n+1  a",
        lines: &[
            ReferenceLine {
                text: "-1 界界",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1  a",
                kind: Kind::Added,
                changes: &[(4, 5)],
            },
        ],
    },
    Reference {
        name: "finite-24-12",
        source: "-1 界界\n+1   ",
        lines: &[
            ReferenceLine {
                text: "-1 界界",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1   ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-24-13",
        source: "-1 界界\n+1  _",
        lines: &[
            ReferenceLine {
                text: "-1 界界",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1  _",
                kind: Kind::Added,
                changes: &[(4, 5)],
            },
        ],
    },
    Reference {
        name: "finite-24-14",
        source: "-1 界界\n+1  界",
        lines: &[
            ReferenceLine {
                text: "-1  界界",
                kind: Kind::Removed,
                changes: &[(7, 10)],
            },
            ReferenceLine {
                text: "+1  界",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-24-15",
        source: "-1 界界\n+1  é",
        lines: &[
            ReferenceLine {
                text: "-1 界界",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1  é",
                kind: Kind::Added,
                changes: &[(4, 7)],
            },
        ],
    },
    Reference {
        name: "finite-24-16",
        source: "-1 界界\n+1 _a",
        lines: &[
            ReferenceLine {
                text: "-1 界界",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1 _a",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-24-17",
        source: "-1 界界\n+1 _ ",
        lines: &[
            ReferenceLine {
                text: "-1 界界",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1 _ ",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-24-18",
        source: "-1 界界\n+1 __",
        lines: &[
            ReferenceLine {
                text: "-1 界界",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1 __",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-24-19",
        source: "-1 界界\n+1 _界",
        lines: &[
            ReferenceLine {
                text: "-1 界界",
                kind: Kind::Removed,
                changes: &[(6, 9)],
            },
            ReferenceLine {
                text: "+1 _界",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-24-20",
        source: "-1 界界\n+1 _é",
        lines: &[
            ReferenceLine {
                text: "-1 界界",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1 _é",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-24-21",
        source: "-1 界界\n+1 界a",
        lines: &[
            ReferenceLine {
                text: "-1 界界",
                kind: Kind::Removed,
                changes: &[(6, 9)],
            },
            ReferenceLine {
                text: "+1 界a",
                kind: Kind::Added,
                changes: &[(6, 7)],
            },
        ],
    },
    Reference {
        name: "finite-24-22",
        source: "-1 界界\n+1 界 ",
        lines: &[
            ReferenceLine {
                text: "-1 界 界",
                kind: Kind::Removed,
                changes: &[(7, 10)],
            },
            ReferenceLine {
                text: "+1 界 ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-24-23",
        source: "-1 界界\n+1 界_",
        lines: &[
            ReferenceLine {
                text: "-1 界界",
                kind: Kind::Removed,
                changes: &[(6, 9)],
            },
            ReferenceLine {
                text: "+1 界_",
                kind: Kind::Added,
                changes: &[(6, 7)],
            },
        ],
    },
    Reference {
        name: "finite-24-24",
        source: "-1 界界\n+1 界界",
        lines: &[
            ReferenceLine {
                text: "-1 界界",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 界界",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-24-25",
        source: "-1 界界\n+1 界é",
        lines: &[
            ReferenceLine {
                text: "-1 界界",
                kind: Kind::Removed,
                changes: &[(6, 9)],
            },
            ReferenceLine {
                text: "+1 界é",
                kind: Kind::Added,
                changes: &[(6, 9)],
            },
        ],
    },
    Reference {
        name: "finite-24-26",
        source: "-1 界界\n+1 éa",
        lines: &[
            ReferenceLine {
                text: "-1 界界",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1 éa",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-24-27",
        source: "-1 界界\n+1 é ",
        lines: &[
            ReferenceLine {
                text: "-1 界界",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1 é ",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-24-28",
        source: "-1 界界\n+1 é_",
        lines: &[
            ReferenceLine {
                text: "-1 界界",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1 é_",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-24-29",
        source: "-1 界界\n+1 é界",
        lines: &[
            ReferenceLine {
                text: "-1 界界",
                kind: Kind::Removed,
                changes: &[(6, 9)],
            },
            ReferenceLine {
                text: "+1 é界",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-24-30",
        source: "-1 界界\n+1 éé",
        lines: &[
            ReferenceLine {
                text: "-1 界界",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1 éé",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-25-0",
        source: "-1 界é\n+1 ",
        lines: &[
            ReferenceLine {
                text: "-1 界é",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1 ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-25-1",
        source: "-1 界é\n+1 a",
        lines: &[
            ReferenceLine {
                text: "-1 界é",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1 a",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-25-2",
        source: "-1 界é\n+1  ",
        lines: &[
            ReferenceLine {
                text: "-1 界é",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1  ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-25-3",
        source: "-1 界é\n+1 _",
        lines: &[
            ReferenceLine {
                text: "-1 界é",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1 _",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-25-4",
        source: "-1 界é\n+1 界",
        lines: &[
            ReferenceLine {
                text: "-1 界é",
                kind: Kind::Removed,
                changes: &[(6, 9)],
            },
            ReferenceLine {
                text: "+1 界",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-25-5",
        source: "-1 界é\n+1 é",
        lines: &[
            ReferenceLine {
                text: "-1 界é",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 é",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-25-6",
        source: "-1 界é\n+1 aa",
        lines: &[
            ReferenceLine {
                text: "-1 界é",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1 aa",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-25-7",
        source: "-1 界é\n+1 a ",
        lines: &[
            ReferenceLine {
                text: "-1 界é",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1 a ",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-25-8",
        source: "-1 界é\n+1 a_",
        lines: &[
            ReferenceLine {
                text: "-1 界é",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1 a_",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-25-9",
        source: "-1 界é\n+1 a界",
        lines: &[
            ReferenceLine {
                text: "-1 界é",
                kind: Kind::Removed,
                changes: &[(6, 9)],
            },
            ReferenceLine {
                text: "+1 a界",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-25-10",
        source: "-1 界é\n+1 aé",
        lines: &[
            ReferenceLine {
                text: "-1 界é",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 aé",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-25-11",
        source: "-1 界é\n+1  a",
        lines: &[
            ReferenceLine {
                text: "-1 界é",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1  a",
                kind: Kind::Added,
                changes: &[(4, 5)],
            },
        ],
    },
    Reference {
        name: "finite-25-12",
        source: "-1 界é\n+1   ",
        lines: &[
            ReferenceLine {
                text: "-1 界é",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1   ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-25-13",
        source: "-1 界é\n+1  _",
        lines: &[
            ReferenceLine {
                text: "-1 界é",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1  _",
                kind: Kind::Added,
                changes: &[(4, 5)],
            },
        ],
    },
    Reference {
        name: "finite-25-14",
        source: "-1 界é\n+1  界",
        lines: &[
            ReferenceLine {
                text: "-1  界é",
                kind: Kind::Removed,
                changes: &[(7, 10)],
            },
            ReferenceLine {
                text: "+1  界",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-25-15",
        source: "-1 界é\n+1  é",
        lines: &[
            ReferenceLine {
                text: "-1 界 é",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1  é",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-25-16",
        source: "-1 界é\n+1 _a",
        lines: &[
            ReferenceLine {
                text: "-1 界é",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1 _a",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-25-17",
        source: "-1 界é\n+1 _ ",
        lines: &[
            ReferenceLine {
                text: "-1 界é",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1 _ ",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-25-18",
        source: "-1 界é\n+1 __",
        lines: &[
            ReferenceLine {
                text: "-1 界é",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1 __",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-25-19",
        source: "-1 界é\n+1 _界",
        lines: &[
            ReferenceLine {
                text: "-1 界é",
                kind: Kind::Removed,
                changes: &[(6, 9)],
            },
            ReferenceLine {
                text: "+1 _界",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-25-20",
        source: "-1 界é\n+1 _é",
        lines: &[
            ReferenceLine {
                text: "-1 界é",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 _é",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-25-21",
        source: "-1 界é\n+1 界a",
        lines: &[
            ReferenceLine {
                text: "-1 界é",
                kind: Kind::Removed,
                changes: &[(6, 9)],
            },
            ReferenceLine {
                text: "+1 界a",
                kind: Kind::Added,
                changes: &[(6, 7)],
            },
        ],
    },
    Reference {
        name: "finite-25-22",
        source: "-1 界é\n+1 界 ",
        lines: &[
            ReferenceLine {
                text: "-1 界 é",
                kind: Kind::Removed,
                changes: &[(7, 10)],
            },
            ReferenceLine {
                text: "+1 界 ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-25-23",
        source: "-1 界é\n+1 界_",
        lines: &[
            ReferenceLine {
                text: "-1 界é",
                kind: Kind::Removed,
                changes: &[(6, 9)],
            },
            ReferenceLine {
                text: "+1 界_",
                kind: Kind::Added,
                changes: &[(6, 7)],
            },
        ],
    },
    Reference {
        name: "finite-25-24",
        source: "-1 界é\n+1 界界",
        lines: &[
            ReferenceLine {
                text: "-1 界é",
                kind: Kind::Removed,
                changes: &[(6, 9)],
            },
            ReferenceLine {
                text: "+1 界界",
                kind: Kind::Added,
                changes: &[(6, 9)],
            },
        ],
    },
    Reference {
        name: "finite-25-25",
        source: "-1 界é\n+1 界é",
        lines: &[
            ReferenceLine {
                text: "-1 界é",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 界é",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-25-26",
        source: "-1 界é\n+1 éa",
        lines: &[
            ReferenceLine {
                text: "-1 界é",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 éa",
                kind: Kind::Added,
                changes: &[(6, 7)],
            },
        ],
    },
    Reference {
        name: "finite-25-27",
        source: "-1 界é\n+1 é ",
        lines: &[
            ReferenceLine {
                text: "-1 界é ",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 é ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-25-28",
        source: "-1 界é\n+1 é_",
        lines: &[
            ReferenceLine {
                text: "-1 界é",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 é_",
                kind: Kind::Added,
                changes: &[(6, 7)],
            },
        ],
    },
    Reference {
        name: "finite-25-29",
        source: "-1 界é\n+1 é界",
        lines: &[
            ReferenceLine {
                text: "-1 界é",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 é界",
                kind: Kind::Added,
                changes: &[(6, 9)],
            },
        ],
    },
    Reference {
        name: "finite-25-30",
        source: "-1 界é\n+1 éé",
        lines: &[
            ReferenceLine {
                text: "-1 界é",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 éé",
                kind: Kind::Added,
                changes: &[(6, 9)],
            },
        ],
    },
    Reference {
        name: "finite-26-0",
        source: "-1 éa\n+1 ",
        lines: &[
            ReferenceLine {
                text: "-1 éa",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-26-1",
        source: "-1 éa\n+1 a",
        lines: &[
            ReferenceLine {
                text: "-1 éa",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 a",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-26-2",
        source: "-1 éa\n+1  ",
        lines: &[
            ReferenceLine {
                text: "-1 éa",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1  ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-26-3",
        source: "-1 éa\n+1 _",
        lines: &[
            ReferenceLine {
                text: "-1 éa",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 _",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-26-4",
        source: "-1 éa\n+1 界",
        lines: &[
            ReferenceLine {
                text: "-1 éa",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 界",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-26-5",
        source: "-1 éa\n+1 é",
        lines: &[
            ReferenceLine {
                text: "-1 éa",
                kind: Kind::Removed,
                changes: &[(6, 7)],
            },
            ReferenceLine {
                text: "+1 é",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-26-6",
        source: "-1 éa\n+1 aa",
        lines: &[
            ReferenceLine {
                text: "-1 éa",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 aa",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-26-7",
        source: "-1 éa\n+1 a ",
        lines: &[
            ReferenceLine {
                text: "-1 éa ",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 a ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-26-8",
        source: "-1 éa\n+1 a_",
        lines: &[
            ReferenceLine {
                text: "-1 éa",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 a_",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-26-9",
        source: "-1 éa\n+1 a界",
        lines: &[
            ReferenceLine {
                text: "-1 éa",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 a界",
                kind: Kind::Added,
                changes: &[(4, 7)],
            },
        ],
    },
    Reference {
        name: "finite-26-10",
        source: "-1 éa\n+1 aé",
        lines: &[
            ReferenceLine {
                text: "-1 éa",
                kind: Kind::Removed,
                changes: &[(3, 4), (6, 7)],
            },
            ReferenceLine {
                text: "+1 aé",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-26-11",
        source: "-1 éa\n+1  a",
        lines: &[
            ReferenceLine {
                text: "-1 é a",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1  a",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-26-12",
        source: "-1 éa\n+1   ",
        lines: &[
            ReferenceLine {
                text: "-1 éa",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1   ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-26-13",
        source: "-1 éa\n+1  _",
        lines: &[
            ReferenceLine {
                text: "-1 éa",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1  _",
                kind: Kind::Added,
                changes: &[(4, 5)],
            },
        ],
    },
    Reference {
        name: "finite-26-14",
        source: "-1 éa\n+1  界",
        lines: &[
            ReferenceLine {
                text: "-1 éa",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1  界",
                kind: Kind::Added,
                changes: &[(4, 7)],
            },
        ],
    },
    Reference {
        name: "finite-26-15",
        source: "-1 éa\n+1  é",
        lines: &[
            ReferenceLine {
                text: "-1  éa",
                kind: Kind::Removed,
                changes: &[(7, 8)],
            },
            ReferenceLine {
                text: "+1  é",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-26-16",
        source: "-1 éa\n+1 _a",
        lines: &[
            ReferenceLine {
                text: "-1 éa",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 _a",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-26-17",
        source: "-1 éa\n+1 _ ",
        lines: &[
            ReferenceLine {
                text: "-1 éa",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 _ ",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-26-18",
        source: "-1 éa\n+1 __",
        lines: &[
            ReferenceLine {
                text: "-1 éa",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 __",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-26-19",
        source: "-1 éa\n+1 _界",
        lines: &[
            ReferenceLine {
                text: "-1 éa",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 _界",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-26-20",
        source: "-1 éa\n+1 _é",
        lines: &[
            ReferenceLine {
                text: "-1 éa",
                kind: Kind::Removed,
                changes: &[(3, 4), (6, 7)],
            },
            ReferenceLine {
                text: "+1 _é",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-26-21",
        source: "-1 éa\n+1 界a",
        lines: &[
            ReferenceLine {
                text: "-1 éa",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 界a",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-26-22",
        source: "-1 éa\n+1 界 ",
        lines: &[
            ReferenceLine {
                text: "-1 éa",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 界 ",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-26-23",
        source: "-1 éa\n+1 界_",
        lines: &[
            ReferenceLine {
                text: "-1 éa",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 界_",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-26-24",
        source: "-1 éa\n+1 界界",
        lines: &[
            ReferenceLine {
                text: "-1 éa",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 界界",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-26-25",
        source: "-1 éa\n+1 界é",
        lines: &[
            ReferenceLine {
                text: "-1 éa",
                kind: Kind::Removed,
                changes: &[(6, 7)],
            },
            ReferenceLine {
                text: "+1 界é",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-26-26",
        source: "-1 éa\n+1 éa",
        lines: &[
            ReferenceLine {
                text: "-1 éa",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 éa",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-26-27",
        source: "-1 éa\n+1 é ",
        lines: &[
            ReferenceLine {
                text: "-1 é a",
                kind: Kind::Removed,
                changes: &[(7, 8)],
            },
            ReferenceLine {
                text: "+1 é ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-26-28",
        source: "-1 éa\n+1 é_",
        lines: &[
            ReferenceLine {
                text: "-1 éa",
                kind: Kind::Removed,
                changes: &[(6, 7)],
            },
            ReferenceLine {
                text: "+1 é_",
                kind: Kind::Added,
                changes: &[(6, 7)],
            },
        ],
    },
    Reference {
        name: "finite-26-29",
        source: "-1 éa\n+1 é界",
        lines: &[
            ReferenceLine {
                text: "-1 éa",
                kind: Kind::Removed,
                changes: &[(6, 7)],
            },
            ReferenceLine {
                text: "+1 é界",
                kind: Kind::Added,
                changes: &[(6, 9)],
            },
        ],
    },
    Reference {
        name: "finite-26-30",
        source: "-1 éa\n+1 éé",
        lines: &[
            ReferenceLine {
                text: "-1 éa",
                kind: Kind::Removed,
                changes: &[(6, 7)],
            },
            ReferenceLine {
                text: "+1 éé",
                kind: Kind::Added,
                changes: &[(6, 9)],
            },
        ],
    },
    Reference {
        name: "finite-27-0",
        source: "-1 é \n+1 ",
        lines: &[
            ReferenceLine {
                text: "-1 é ",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-27-1",
        source: "-1 é \n+1 a",
        lines: &[
            ReferenceLine {
                text: "-1 é ",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 a",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-27-2",
        source: "-1 é \n+1  ",
        lines: &[
            ReferenceLine {
                text: "-1 é ",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1  ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-27-3",
        source: "-1 é \n+1 _",
        lines: &[
            ReferenceLine {
                text: "-1 é ",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 _",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-27-4",
        source: "-1 é \n+1 界",
        lines: &[
            ReferenceLine {
                text: "-1 é ",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 界",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-27-5",
        source: "-1 é \n+1 é",
        lines: &[
            ReferenceLine {
                text: "-1 é",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 é",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-27-6",
        source: "-1 é \n+1 aa",
        lines: &[
            ReferenceLine {
                text: "-1 é ",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 aa",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-27-7",
        source: "-1 é \n+1 a ",
        lines: &[
            ReferenceLine {
                text: "-1 é ",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 a ",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-27-8",
        source: "-1 é \n+1 a_",
        lines: &[
            ReferenceLine {
                text: "-1 é ",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 a_",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-27-9",
        source: "-1 é \n+1 a界",
        lines: &[
            ReferenceLine {
                text: "-1 é ",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 a界",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-27-10",
        source: "-1 é \n+1 aé",
        lines: &[
            ReferenceLine {
                text: "-1 é",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1 aé",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-27-11",
        source: "-1 é \n+1  a",
        lines: &[
            ReferenceLine {
                text: "-1 é ",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1  a",
                kind: Kind::Added,
                changes: &[(4, 5)],
            },
        ],
    },
    Reference {
        name: "finite-27-12",
        source: "-1 é \n+1   ",
        lines: &[
            ReferenceLine {
                text: "-1 é ",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1   ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-27-13",
        source: "-1 é \n+1  _",
        lines: &[
            ReferenceLine {
                text: "-1 é ",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1  _",
                kind: Kind::Added,
                changes: &[(4, 5)],
            },
        ],
    },
    Reference {
        name: "finite-27-14",
        source: "-1 é \n+1  界",
        lines: &[
            ReferenceLine {
                text: "-1 é ",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1  界",
                kind: Kind::Added,
                changes: &[(4, 7)],
            },
        ],
    },
    Reference {
        name: "finite-27-15",
        source: "-1 é \n+1  é",
        lines: &[
            ReferenceLine {
                text: "-1  é",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1  é",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-27-16",
        source: "-1 é \n+1 _a",
        lines: &[
            ReferenceLine {
                text: "-1 é ",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 _a",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-27-17",
        source: "-1 é \n+1 _ ",
        lines: &[
            ReferenceLine {
                text: "-1 é ",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 _ ",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-27-18",
        source: "-1 é \n+1 __",
        lines: &[
            ReferenceLine {
                text: "-1 é ",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 __",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-27-19",
        source: "-1 é \n+1 _界",
        lines: &[
            ReferenceLine {
                text: "-1 é ",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 _界",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-27-20",
        source: "-1 é \n+1 _é",
        lines: &[
            ReferenceLine {
                text: "-1 é",
                kind: Kind::Removed,
                changes: &[(3, 4)],
            },
            ReferenceLine {
                text: "+1 _é",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-27-21",
        source: "-1 é \n+1 界a",
        lines: &[
            ReferenceLine {
                text: "-1 é ",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 界a",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-27-22",
        source: "-1 é \n+1 界 ",
        lines: &[
            ReferenceLine {
                text: "-1 é ",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 界 ",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-27-23",
        source: "-1 é \n+1 界_",
        lines: &[
            ReferenceLine {
                text: "-1 é ",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 界_",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-27-24",
        source: "-1 é \n+1 界界",
        lines: &[
            ReferenceLine {
                text: "-1 é ",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 界界",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-27-25",
        source: "-1 é \n+1 界é",
        lines: &[
            ReferenceLine {
                text: "-1 é",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 界é",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-27-26",
        source: "-1 é \n+1 éa",
        lines: &[
            ReferenceLine {
                text: "-1 é",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 éa",
                kind: Kind::Added,
                changes: &[(6, 7)],
            },
        ],
    },
    Reference {
        name: "finite-27-27",
        source: "-1 é \n+1 é ",
        lines: &[
            ReferenceLine {
                text: "-1 é ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 é ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-27-28",
        source: "-1 é \n+1 é_",
        lines: &[
            ReferenceLine {
                text: "-1 é",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 é_",
                kind: Kind::Added,
                changes: &[(6, 7)],
            },
        ],
    },
    Reference {
        name: "finite-27-29",
        source: "-1 é \n+1 é界",
        lines: &[
            ReferenceLine {
                text: "-1 é",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 é界",
                kind: Kind::Added,
                changes: &[(6, 9)],
            },
        ],
    },
    Reference {
        name: "finite-27-30",
        source: "-1 é \n+1 éé",
        lines: &[
            ReferenceLine {
                text: "-1 é",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 éé",
                kind: Kind::Added,
                changes: &[(6, 9)],
            },
        ],
    },
    Reference {
        name: "finite-28-0",
        source: "-1 é_\n+1 ",
        lines: &[
            ReferenceLine {
                text: "-1 é_",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-28-1",
        source: "-1 é_\n+1 a",
        lines: &[
            ReferenceLine {
                text: "-1 é_",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 a",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-28-2",
        source: "-1 é_\n+1  ",
        lines: &[
            ReferenceLine {
                text: "-1 é_",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1  ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-28-3",
        source: "-1 é_\n+1 _",
        lines: &[
            ReferenceLine {
                text: "-1 é_",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 _",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-28-4",
        source: "-1 é_\n+1 界",
        lines: &[
            ReferenceLine {
                text: "-1 é_",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 界",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-28-5",
        source: "-1 é_\n+1 é",
        lines: &[
            ReferenceLine {
                text: "-1 é_",
                kind: Kind::Removed,
                changes: &[(6, 7)],
            },
            ReferenceLine {
                text: "+1 é",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-28-6",
        source: "-1 é_\n+1 aa",
        lines: &[
            ReferenceLine {
                text: "-1 é_",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 aa",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-28-7",
        source: "-1 é_\n+1 a ",
        lines: &[
            ReferenceLine {
                text: "-1 é_",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 a ",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-28-8",
        source: "-1 é_\n+1 a_",
        lines: &[
            ReferenceLine {
                text: "-1 é_",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 a_",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-28-9",
        source: "-1 é_\n+1 a界",
        lines: &[
            ReferenceLine {
                text: "-1 é_",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 a界",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-28-10",
        source: "-1 é_\n+1 aé",
        lines: &[
            ReferenceLine {
                text: "-1 é_",
                kind: Kind::Removed,
                changes: &[(3, 4), (6, 7)],
            },
            ReferenceLine {
                text: "+1 aé",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-28-11",
        source: "-1 é_\n+1  a",
        lines: &[
            ReferenceLine {
                text: "-1 é_",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1  a",
                kind: Kind::Added,
                changes: &[(4, 5)],
            },
        ],
    },
    Reference {
        name: "finite-28-12",
        source: "-1 é_\n+1   ",
        lines: &[
            ReferenceLine {
                text: "-1 é_",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1   ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-28-13",
        source: "-1 é_\n+1  _",
        lines: &[
            ReferenceLine {
                text: "-1 é _",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1  _",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-28-14",
        source: "-1 é_\n+1  界",
        lines: &[
            ReferenceLine {
                text: "-1 é_",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1  界",
                kind: Kind::Added,
                changes: &[(4, 7)],
            },
        ],
    },
    Reference {
        name: "finite-28-15",
        source: "-1 é_\n+1  é",
        lines: &[
            ReferenceLine {
                text: "-1  é_",
                kind: Kind::Removed,
                changes: &[(7, 8)],
            },
            ReferenceLine {
                text: "+1  é",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-28-16",
        source: "-1 é_\n+1 _a",
        lines: &[
            ReferenceLine {
                text: "-1 é_",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 _a",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-28-17",
        source: "-1 é_\n+1 _ ",
        lines: &[
            ReferenceLine {
                text: "-1 é_ ",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 _ ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-28-18",
        source: "-1 é_\n+1 __",
        lines: &[
            ReferenceLine {
                text: "-1 é_",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 __",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-28-19",
        source: "-1 é_\n+1 _界",
        lines: &[
            ReferenceLine {
                text: "-1 é_",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 _界",
                kind: Kind::Added,
                changes: &[(4, 7)],
            },
        ],
    },
    Reference {
        name: "finite-28-20",
        source: "-1 é_\n+1 _é",
        lines: &[
            ReferenceLine {
                text: "-1 é_",
                kind: Kind::Removed,
                changes: &[(3, 4), (6, 7)],
            },
            ReferenceLine {
                text: "+1 _é",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-28-21",
        source: "-1 é_\n+1 界a",
        lines: &[
            ReferenceLine {
                text: "-1 é_",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 界a",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-28-22",
        source: "-1 é_\n+1 界 ",
        lines: &[
            ReferenceLine {
                text: "-1 é_",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 界 ",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-28-23",
        source: "-1 é_\n+1 界_",
        lines: &[
            ReferenceLine {
                text: "-1 é_",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 界_",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-28-24",
        source: "-1 é_\n+1 界界",
        lines: &[
            ReferenceLine {
                text: "-1 é_",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 界界",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-28-25",
        source: "-1 é_\n+1 界é",
        lines: &[
            ReferenceLine {
                text: "-1 é_",
                kind: Kind::Removed,
                changes: &[(6, 7)],
            },
            ReferenceLine {
                text: "+1 界é",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-28-26",
        source: "-1 é_\n+1 éa",
        lines: &[
            ReferenceLine {
                text: "-1 é_",
                kind: Kind::Removed,
                changes: &[(6, 7)],
            },
            ReferenceLine {
                text: "+1 éa",
                kind: Kind::Added,
                changes: &[(6, 7)],
            },
        ],
    },
    Reference {
        name: "finite-28-27",
        source: "-1 é_\n+1 é ",
        lines: &[
            ReferenceLine {
                text: "-1 é _",
                kind: Kind::Removed,
                changes: &[(7, 8)],
            },
            ReferenceLine {
                text: "+1 é ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-28-28",
        source: "-1 é_\n+1 é_",
        lines: &[
            ReferenceLine {
                text: "-1 é_",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 é_",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-28-29",
        source: "-1 é_\n+1 é界",
        lines: &[
            ReferenceLine {
                text: "-1 é_",
                kind: Kind::Removed,
                changes: &[(6, 7)],
            },
            ReferenceLine {
                text: "+1 é界",
                kind: Kind::Added,
                changes: &[(6, 9)],
            },
        ],
    },
    Reference {
        name: "finite-28-30",
        source: "-1 é_\n+1 éé",
        lines: &[
            ReferenceLine {
                text: "-1 é_",
                kind: Kind::Removed,
                changes: &[(6, 7)],
            },
            ReferenceLine {
                text: "+1 éé",
                kind: Kind::Added,
                changes: &[(6, 9)],
            },
        ],
    },
    Reference {
        name: "finite-29-0",
        source: "-1 é界\n+1 ",
        lines: &[
            ReferenceLine {
                text: "-1 é界",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1 ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-29-1",
        source: "-1 é界\n+1 a",
        lines: &[
            ReferenceLine {
                text: "-1 é界",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1 a",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-29-2",
        source: "-1 é界\n+1  ",
        lines: &[
            ReferenceLine {
                text: "-1 é界",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1  ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-29-3",
        source: "-1 é界\n+1 _",
        lines: &[
            ReferenceLine {
                text: "-1 é界",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1 _",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-29-4",
        source: "-1 é界\n+1 界",
        lines: &[
            ReferenceLine {
                text: "-1 é界",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 界",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-29-5",
        source: "-1 é界\n+1 é",
        lines: &[
            ReferenceLine {
                text: "-1 é界",
                kind: Kind::Removed,
                changes: &[(6, 9)],
            },
            ReferenceLine {
                text: "+1 é",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-29-6",
        source: "-1 é界\n+1 aa",
        lines: &[
            ReferenceLine {
                text: "-1 é界",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1 aa",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-29-7",
        source: "-1 é界\n+1 a ",
        lines: &[
            ReferenceLine {
                text: "-1 é界",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1 a ",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-29-8",
        source: "-1 é界\n+1 a_",
        lines: &[
            ReferenceLine {
                text: "-1 é界",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1 a_",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-29-9",
        source: "-1 é界\n+1 a界",
        lines: &[
            ReferenceLine {
                text: "-1 é界",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 a界",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-29-10",
        source: "-1 é界\n+1 aé",
        lines: &[
            ReferenceLine {
                text: "-1 é界",
                kind: Kind::Removed,
                changes: &[(3, 4), (6, 9)],
            },
            ReferenceLine {
                text: "+1 aé",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-29-11",
        source: "-1 é界\n+1  a",
        lines: &[
            ReferenceLine {
                text: "-1 é界",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1  a",
                kind: Kind::Added,
                changes: &[(4, 5)],
            },
        ],
    },
    Reference {
        name: "finite-29-12",
        source: "-1 é界\n+1   ",
        lines: &[
            ReferenceLine {
                text: "-1 é界",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1   ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-29-13",
        source: "-1 é界\n+1  _",
        lines: &[
            ReferenceLine {
                text: "-1 é界",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1  _",
                kind: Kind::Added,
                changes: &[(4, 5)],
            },
        ],
    },
    Reference {
        name: "finite-29-14",
        source: "-1 é界\n+1  界",
        lines: &[
            ReferenceLine {
                text: "-1 é 界",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1  界",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-29-15",
        source: "-1 é界\n+1  é",
        lines: &[
            ReferenceLine {
                text: "-1  é界",
                kind: Kind::Removed,
                changes: &[(7, 10)],
            },
            ReferenceLine {
                text: "+1  é",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-29-16",
        source: "-1 é界\n+1 _a",
        lines: &[
            ReferenceLine {
                text: "-1 é界",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1 _a",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-29-17",
        source: "-1 é界\n+1 _ ",
        lines: &[
            ReferenceLine {
                text: "-1 é界",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1 _ ",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-29-18",
        source: "-1 é界\n+1 __",
        lines: &[
            ReferenceLine {
                text: "-1 é界",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1 __",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-29-19",
        source: "-1 é界\n+1 _界",
        lines: &[
            ReferenceLine {
                text: "-1 é界",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 _界",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-29-20",
        source: "-1 é界\n+1 _é",
        lines: &[
            ReferenceLine {
                text: "-1 é界",
                kind: Kind::Removed,
                changes: &[(3, 4), (6, 9)],
            },
            ReferenceLine {
                text: "+1 _é",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-29-21",
        source: "-1 é界\n+1 界a",
        lines: &[
            ReferenceLine {
                text: "-1 é界",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 界a",
                kind: Kind::Added,
                changes: &[(6, 7)],
            },
        ],
    },
    Reference {
        name: "finite-29-22",
        source: "-1 é界\n+1 界 ",
        lines: &[
            ReferenceLine {
                text: "-1 é界 ",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 界 ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-29-23",
        source: "-1 é界\n+1 界_",
        lines: &[
            ReferenceLine {
                text: "-1 é界",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 界_",
                kind: Kind::Added,
                changes: &[(6, 7)],
            },
        ],
    },
    Reference {
        name: "finite-29-24",
        source: "-1 é界\n+1 界界",
        lines: &[
            ReferenceLine {
                text: "-1 é界",
                kind: Kind::Removed,
                changes: &[(3, 6)],
            },
            ReferenceLine {
                text: "+1 界界",
                kind: Kind::Added,
                changes: &[(6, 9)],
            },
        ],
    },
    Reference {
        name: "finite-29-25",
        source: "-1 é界\n+1 界é",
        lines: &[
            ReferenceLine {
                text: "-1 é界",
                kind: Kind::Removed,
                changes: &[(6, 9)],
            },
            ReferenceLine {
                text: "+1 界é",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-29-26",
        source: "-1 é界\n+1 éa",
        lines: &[
            ReferenceLine {
                text: "-1 é界",
                kind: Kind::Removed,
                changes: &[(6, 9)],
            },
            ReferenceLine {
                text: "+1 éa",
                kind: Kind::Added,
                changes: &[(6, 7)],
            },
        ],
    },
    Reference {
        name: "finite-29-27",
        source: "-1 é界\n+1 é ",
        lines: &[
            ReferenceLine {
                text: "-1 é 界",
                kind: Kind::Removed,
                changes: &[(7, 10)],
            },
            ReferenceLine {
                text: "+1 é ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-29-28",
        source: "-1 é界\n+1 é_",
        lines: &[
            ReferenceLine {
                text: "-1 é界",
                kind: Kind::Removed,
                changes: &[(6, 9)],
            },
            ReferenceLine {
                text: "+1 é_",
                kind: Kind::Added,
                changes: &[(6, 7)],
            },
        ],
    },
    Reference {
        name: "finite-29-29",
        source: "-1 é界\n+1 é界",
        lines: &[
            ReferenceLine {
                text: "-1 é界",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 é界",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-29-30",
        source: "-1 é界\n+1 éé",
        lines: &[
            ReferenceLine {
                text: "-1 é界",
                kind: Kind::Removed,
                changes: &[(6, 9)],
            },
            ReferenceLine {
                text: "+1 éé",
                kind: Kind::Added,
                changes: &[(6, 9)],
            },
        ],
    },
    Reference {
        name: "finite-30-0",
        source: "-1 éé\n+1 ",
        lines: &[
            ReferenceLine {
                text: "-1 éé",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1 ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-30-1",
        source: "-1 éé\n+1 a",
        lines: &[
            ReferenceLine {
                text: "-1 éé",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1 a",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-30-2",
        source: "-1 éé\n+1  ",
        lines: &[
            ReferenceLine {
                text: "-1 éé",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1  ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-30-3",
        source: "-1 éé\n+1 _",
        lines: &[
            ReferenceLine {
                text: "-1 éé",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1 _",
                kind: Kind::Added,
                changes: &[(3, 4)],
            },
        ],
    },
    Reference {
        name: "finite-30-4",
        source: "-1 éé\n+1 界",
        lines: &[
            ReferenceLine {
                text: "-1 éé",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1 界",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-30-5",
        source: "-1 éé\n+1 é",
        lines: &[
            ReferenceLine {
                text: "-1 éé",
                kind: Kind::Removed,
                changes: &[(6, 9)],
            },
            ReferenceLine {
                text: "+1 é",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-30-6",
        source: "-1 éé\n+1 aa",
        lines: &[
            ReferenceLine {
                text: "-1 éé",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1 aa",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-30-7",
        source: "-1 éé\n+1 a ",
        lines: &[
            ReferenceLine {
                text: "-1 éé",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1 a ",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-30-8",
        source: "-1 éé\n+1 a_",
        lines: &[
            ReferenceLine {
                text: "-1 éé",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1 a_",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-30-9",
        source: "-1 éé\n+1 a界",
        lines: &[
            ReferenceLine {
                text: "-1 éé",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1 a界",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-30-10",
        source: "-1 éé\n+1 aé",
        lines: &[
            ReferenceLine {
                text: "-1 éé",
                kind: Kind::Removed,
                changes: &[(3, 4), (6, 9)],
            },
            ReferenceLine {
                text: "+1 aé",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-30-11",
        source: "-1 éé\n+1  a",
        lines: &[
            ReferenceLine {
                text: "-1 éé",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1  a",
                kind: Kind::Added,
                changes: &[(4, 5)],
            },
        ],
    },
    Reference {
        name: "finite-30-12",
        source: "-1 éé\n+1   ",
        lines: &[
            ReferenceLine {
                text: "-1 éé",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1   ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-30-13",
        source: "-1 éé\n+1  _",
        lines: &[
            ReferenceLine {
                text: "-1 éé",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1  _",
                kind: Kind::Added,
                changes: &[(4, 5)],
            },
        ],
    },
    Reference {
        name: "finite-30-14",
        source: "-1 éé\n+1  界",
        lines: &[
            ReferenceLine {
                text: "-1 éé",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1  界",
                kind: Kind::Added,
                changes: &[(4, 7)],
            },
        ],
    },
    Reference {
        name: "finite-30-15",
        source: "-1 éé\n+1  é",
        lines: &[
            ReferenceLine {
                text: "-1  éé",
                kind: Kind::Removed,
                changes: &[(7, 10)],
            },
            ReferenceLine {
                text: "+1  é",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-30-16",
        source: "-1 éé\n+1 _a",
        lines: &[
            ReferenceLine {
                text: "-1 éé",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1 _a",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-30-17",
        source: "-1 éé\n+1 _ ",
        lines: &[
            ReferenceLine {
                text: "-1 éé",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1 _ ",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-30-18",
        source: "-1 éé\n+1 __",
        lines: &[
            ReferenceLine {
                text: "-1 éé",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1 __",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-30-19",
        source: "-1 éé\n+1 _界",
        lines: &[
            ReferenceLine {
                text: "-1 éé",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1 _界",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-30-20",
        source: "-1 éé\n+1 _é",
        lines: &[
            ReferenceLine {
                text: "-1 éé",
                kind: Kind::Removed,
                changes: &[(3, 4), (6, 9)],
            },
            ReferenceLine {
                text: "+1 _é",
                kind: Kind::Added,
                changes: &[(3, 5)],
            },
        ],
    },
    Reference {
        name: "finite-30-21",
        source: "-1 éé\n+1 界a",
        lines: &[
            ReferenceLine {
                text: "-1 éé",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1 界a",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-30-22",
        source: "-1 éé\n+1 界 ",
        lines: &[
            ReferenceLine {
                text: "-1 éé",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1 界 ",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-30-23",
        source: "-1 éé\n+1 界_",
        lines: &[
            ReferenceLine {
                text: "-1 éé",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1 界_",
                kind: Kind::Added,
                changes: &[(3, 7)],
            },
        ],
    },
    Reference {
        name: "finite-30-24",
        source: "-1 éé\n+1 界界",
        lines: &[
            ReferenceLine {
                text: "-1 éé",
                kind: Kind::Removed,
                changes: &[(3, 9)],
            },
            ReferenceLine {
                text: "+1 界界",
                kind: Kind::Added,
                changes: &[(3, 9)],
            },
        ],
    },
    Reference {
        name: "finite-30-25",
        source: "-1 éé\n+1 界é",
        lines: &[
            ReferenceLine {
                text: "-1 éé",
                kind: Kind::Removed,
                changes: &[(6, 9)],
            },
            ReferenceLine {
                text: "+1 界é",
                kind: Kind::Added,
                changes: &[(3, 6)],
            },
        ],
    },
    Reference {
        name: "finite-30-26",
        source: "-1 éé\n+1 éa",
        lines: &[
            ReferenceLine {
                text: "-1 éé",
                kind: Kind::Removed,
                changes: &[(6, 9)],
            },
            ReferenceLine {
                text: "+1 éa",
                kind: Kind::Added,
                changes: &[(6, 7)],
            },
        ],
    },
    Reference {
        name: "finite-30-27",
        source: "-1 éé\n+1 é ",
        lines: &[
            ReferenceLine {
                text: "-1 é é",
                kind: Kind::Removed,
                changes: &[(7, 10)],
            },
            ReferenceLine {
                text: "+1 é ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "finite-30-28",
        source: "-1 éé\n+1 é_",
        lines: &[
            ReferenceLine {
                text: "-1 éé",
                kind: Kind::Removed,
                changes: &[(6, 9)],
            },
            ReferenceLine {
                text: "+1 é_",
                kind: Kind::Added,
                changes: &[(6, 7)],
            },
        ],
    },
    Reference {
        name: "finite-30-29",
        source: "-1 éé\n+1 é界",
        lines: &[
            ReferenceLine {
                text: "-1 éé",
                kind: Kind::Removed,
                changes: &[(6, 9)],
            },
            ReferenceLine {
                text: "+1 é界",
                kind: Kind::Added,
                changes: &[(6, 9)],
            },
        ],
    },
    Reference {
        name: "finite-30-30",
        source: "-1 éé\n+1 éé",
        lines: &[
            ReferenceLine {
                text: "-1 éé",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 éé",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "manual-0",
        source: "-1 foo bar\n+1 bar",
        lines: &[
            ReferenceLine {
                text: "-1 foo bar",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1 bar",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "manual-1",
        source: "-1 foo bar\n+1 foo",
        lines: &[
            ReferenceLine {
                text: "-1 foo bar",
                kind: Kind::Removed,
                changes: &[(7, 10)],
            },
            ReferenceLine {
                text: "+1 foo",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "manual-2",
        source: "-1 foo  bar\n+1  bar",
        lines: &[
            ReferenceLine {
                text: "-1 foo  bar",
                kind: Kind::Removed,
                changes: &[(3, 7)],
            },
            ReferenceLine {
                text: "+1  bar",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "manual-3",
        source: "-1  bar \n+1 bar",
        lines: &[
            ReferenceLine {
                text: "-1 bar",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 bar",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "manual-4",
        source: "-1   \n+1  ",
        lines: &[
            ReferenceLine {
                text: "-1  ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1  ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "manual-5",
        source: "-1 \n+1  ",
        lines: &[
            ReferenceLine {
                text: "-1 ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1  ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "manual-6",
        source: "-1 foo\tbar baz\n+1 foo baz",
        lines: &[
            ReferenceLine {
                text: "-1 foo   bar baz",
                kind: Kind::Removed,
                changes: &[(9, 13)],
            },
            ReferenceLine {
                text: "+1 foo baz",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "manual-7",
        source: "-1   alpha\n+1 alpha  ",
        lines: &[
            ReferenceLine {
                text: "-1 alpha  ",
                kind: Kind::Removed,
                changes: &[],
            },
            ReferenceLine {
                text: "+1 alpha  ",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "manual-8",
        source: "-1 a,a,a\n+1 a,a",
        lines: &[
            ReferenceLine {
                text: "-1 a,a,a",
                kind: Kind::Removed,
                changes: &[(6, 8)],
            },
            ReferenceLine {
                text: "+1 a,a",
                kind: Kind::Added,
                changes: &[],
            },
        ],
    },
    Reference {
        name: "manual-9",
        source: "-1  one two\n+1 two one ",
        lines: &[
            ReferenceLine {
                text: "-1  one two ",
                kind: Kind::Removed,
                changes: &[(4, 8)],
            },
            ReferenceLine {
                text: "+1 two one ",
                kind: Kind::Added,
                changes: &[(7, 11)],
            },
        ],
    },
];
