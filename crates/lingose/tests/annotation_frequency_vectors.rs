//! Generated from the pinned installed Python oracle; do not edit by hand.
//! P0 fixture SHA-256: b76bad280f4653241a3d563223832c4d28f1ffbd4f1978160cfabeeb924fb550
//! Reference baseline SHA-256: 7a2e8090ea35a1773bc85ae9d9e06b45dbaa01d6fca9f51ffb776a6a655e0ac5
//! Installed annotation.py SHA-256: 1ab1aaafd3e2beebac8ce0280ccb344bdf568102b4ff6c44440004ad358b0359
//! Oracle: CPython 3.12.4 / Unicode 15.0.0; source bytes 12583.
//! Canonical vector payload SHA-256: 8c532c7f934baf8d9b89d106587852b06503baecf224ff0fb98482722242ed3e

// Python dynamic TypeError calls are outside Rust's typed call domain.
// They are recorded for coverage; their arguments cannot be supplied to these signatures.
// snapshot-0262: invalid-text.
// snapshot-0263: invalid-text.
// snapshot-0265: invalid-threshold.
// snapshot-0266: invalid-threshold.
// snapshot-0267: invalid-threshold.
// snapshot-0269: keyword-only.
// Positive Python integers beyond i64::MAX map to i64::MAX after sign/range comparison;
// both then cap at 5000, so no integer wrapping or truncation is used.

type PublicCase<'a> = (&'a str, &'a str, i64, &'a str);

#[test]
fn pinned_python_snapshot_and_real_frequency_outputs_match() {
    let cases: &[PublicCase<'_>] = &[
        (
            "snapshot-0208",
            "Abandon the book.",
            0,
            "\u{c5}bando\u{30a}n \u{1e6b}he\u{30a} book.",
        ),
        (
            "snapshot-0209",
            "Abandon the book.",
            1000,
            "\u{c5}bando\u{30a}n the book.",
        ),
        (
            "snapshot-0210",
            "Abandon the book.",
            5000,
            "Abandon the book.",
        ),
        (
            "snapshot-0211",
            "the apple THE book The hour the university the",
            0,
            "\u{1e6b}h\u{113} apple \u{1e6a}HE\u{30a} book \u{1e6a}he\u{30a} \u{1d559}\u{f2}ur \u{1e6b}h\u{113} \u{16b}nive\u{30a}rsit\u{1e8f} \u{1e6b}he\u{30a}",
        ),
        (
            "snapshot-0212",
            "the apple THE book The hour the university the",
            1000,
            "the apple THE book The hour the university the",
        ),
        (
            "snapshot-0213",
            "the apple THE book The hour the university the",
            5000,
            "the apple THE book The hour the university the",
        ),
        (
            "snapshot-0214",
            "the, apple; the\napple; the\n\napple",
            0,
            "\u{1e6b}he\u{30a}, apple; \u{1e6b}h\u{113}\napple; \u{1e6b}he\u{30a}\n\napple",
        ),
        (
            "snapshot-0215",
            "the, apple; the\napple; the\n\napple",
            1000,
            "the, apple; the\napple; the\n\napple",
        ),
        (
            "snapshot-0216",
            "the, apple; the\napple; the\n\napple",
            5000,
            "the, apple; the\napple; the\n\napple",
        ),
        (
            "snapshot-0217",
            "Apple APPLE aPpLe May may US us iPhone McDonald",
            0,
            "Apple APPLE aPpLe M\u{101}y m\u{101}y \u{db}S \u{fb}s \u{12b}Ph\u{14d}ne [McDonald]",
        ),
        (
            "snapshot-0218",
            "Apple APPLE aPpLe May may US us iPhone McDonald",
            1000,
            "Apple APPLE aPpLe May may US us \u{12b}Ph\u{14d}ne [McDonald]",
        ),
        (
            "snapshot-0219",
            "Apple APPLE aPpLe May may US us iPhone McDonald",
            5000,
            "Apple APPLE aPpLe May may US us \u{12b}Ph\u{14d}ne [McDonald]",
        ),
        (
            "snapshot-0220",
            "present record address largely",
            0,
            "pr\u{117}\u{1e61}ent record \u{e5}ddress l\u{e0}rg\u{1d556}l\u{1e8f}",
        ),
        (
            "snapshot-0221",
            "present record address largely",
            1000,
            "present record address l\u{e0}rg\u{1d556}l\u{1e8f}",
        ),
        (
            "snapshot-0222",
            "present record address largely",
            5000,
            "present record address largely",
        ),
        (
            "snapshot-0223",
            "don't doesn't aren't I'm you're o'clock don\u{2019}t doesn\u{2019}t aren\u{2019}t I\u{2019}m you\u{2019}re o\u{2019}clock",
            0,
            "don't d\u{f4}\u{1d556}\u{1e61}n't \u{e0}r\u{1d556}n't I'm yo\u{16b}'re o\u{30a}'clock don\u{2019}t d\u{f4}\u{1d556}\u{1e61}n\u{2019}t \u{e0}r\u{1d556}n\u{2019}t I\u{2019}m yo\u{16b}\u{2019}re o\u{30a}\u{2019}clock",
        ),
        (
            "snapshot-0224",
            "don't doesn't aren't I'm you're o'clock don\u{2019}t doesn\u{2019}t aren\u{2019}t I\u{2019}m you\u{2019}re o\u{2019}clock",
            1000,
            "don't doesn't aren't I'm you're o\u{30a}'clock don\u{2019}t doesn\u{2019}t aren\u{2019}t I\u{2019}m you\u{2019}re o\u{30a}\u{2019}clock",
        ),
        (
            "snapshot-0225",
            "don't doesn't aren't I'm you're o'clock don\u{2019}t doesn\u{2019}t aren\u{2019}t I\u{2019}m you\u{2019}re o\u{2019}clock",
            5000,
            "don't doesn't aren't I'm you're o'clock don\u{2019}t doesn\u{2019}t aren\u{2019}t I\u{2019}m you\u{2019}re o\u{2019}clock",
        ),
        (
            "snapshot-0226",
            "walks boxes baked baking studies studied stopped stopping plays tying",
            0,
            "w\u{e3}lks box\u{117}\u{1e61} b\u{101}k\u{1d556}\u{1e0b} b\u{101}king st\u{fb}di\u{1d556}\u{1e61} st\u{fb}di\u{1d556}d stopp\u{1d556}\u{1e0b} stopping pl\u{101}y\u{1e61} t\u{233}ing",
        ),
        (
            "snapshot-0227",
            "walks boxes baked baking studies studied stopped stopping plays tying",
            1000,
            "walks boxes b\u{101}k\u{1d556}\u{1e0b} b\u{101}king studies studied stopped stopping plays t\u{233}ing",
        ),
        (
            "snapshot-0228",
            "walks boxes baked baking studies studied stopped stopping plays tying",
            5000,
            "walks boxes baked baking studies studied stopped stopping plays tying",
        ),
        (
            "snapshot-0229",
            "ageing singeing tingeing queueing busing singing axes is",
            0,
            "\u{101}g\u{1d556}ing singeing tingeing q\u{1d566}e\u{16b}eing b\u{fb}sing singing axes i\u{1e61}",
        ),
        (
            "snapshot-0230",
            "ageing singeing tingeing queueing busing singing axes is",
            1000,
            "ageing singeing tingeing q\u{1d566}e\u{16b}eing b\u{fb}sing singing axes is",
        ),
        (
            "snapshot-0231",
            "ageing singeing tingeing queueing busing singing axes is",
            5000,
            "ageing singeing tingeing q\u{1d566}e\u{16b}eing busing singing axes is",
        ),
        (
            "snapshot-0232",
            "first-rate second-rate second-puldsm pending-compound",
            0,
            "fi\u{30a}rst-r\u{101}te seco\u{30a}nd-r\u{101}te seco\u{30a}nd-[puldsm] pending-co\u{30a}mp\u{f2}und",
        ),
        (
            "snapshot-0233",
            "first-rate second-rate second-puldsm pending-compound",
            1000,
            "fi\u{30a}rst-r\u{101}te second-rate second-[puldsm] pending-co\u{30a}mp\u{f2}und",
        ),
        (
            "snapshot-0234",
            "first-rate second-rate second-puldsm pending-compound",
            5000,
            "fi\u{30a}rst-r\u{101}te second-rate second-[puldsm] pending-compound",
        ),
        (
            "snapshot-0235",
            "WHALE WHIM YUM w\u{304} \u{1d559} e\u{30a}",
            0,
            "WH\u{100}LE W\u{210d}IM Y\u{db}M w\u{304} \u{1d559} e\u{30a}",
        ),
        (
            "snapshot-0236",
            "WHALE WHIM YUM w\u{304} \u{1d559} e\u{30a}",
            1000,
            "WH\u{100}LE W\u{210d}IM Y\u{db}M w\u{304} \u{1d559} e\u{30a}",
        ),
        (
            "snapshot-0237",
            "WHALE WHIM YUM w\u{304} \u{1d559} e\u{30a}",
            5000,
            "WH\u{100}LE W\u{210d}IM Y\u{db}M w\u{304} \u{1d559} e\u{30a}",
        ),
        (
            "snapshot-0238",
            "unknownwordzz unknown-wordzz who'unknown",
            0,
            "[unknownwordzz] \u{fb}n\u{1d55c}n\u{14d}wn-[wordzz] \u{1d568}h\u{f5}'unknown",
        ),
        (
            "snapshot-0239",
            "unknownwordzz unknown-wordzz who'unknown",
            1000,
            "[unknownwordzz] \u{fb}n\u{1d55c}n\u{14d}wn-[wordzz] who'unknown",
        ),
        (
            "snapshot-0240",
            "unknownwordzz unknown-wordzz who'unknown",
            5000,
            "[unknownwordzz] unknown-[wordzz] who'unknown",
        ),
        (
            "snapshot-0241",
            "caf\u{e9} apple123 \u{4e2d}\u{6587}apple \u{4e2d}\u{6587}\t123 \u{e9} e\u{301}\n\u{1f600}",
            0,
            "caf\u{e9} apple123 \u{4e2d}\u{6587}apple \u{4e2d}\u{6587}\t123 \u{e9} e\u{301}\n\u{1f600}",
        ),
        (
            "snapshot-0242",
            "caf\u{e9} apple123 \u{4e2d}\u{6587}apple \u{4e2d}\u{6587}\t123 \u{e9} e\u{301}\n\u{1f600}",
            1000,
            "caf\u{e9} apple123 \u{4e2d}\u{6587}apple \u{4e2d}\u{6587}\t123 \u{e9} e\u{301}\n\u{1f600}",
        ),
        (
            "snapshot-0243",
            "caf\u{e9} apple123 \u{4e2d}\u{6587}apple \u{4e2d}\u{6587}\t123 \u{e9} e\u{301}\n\u{1f600}",
            5000,
            "caf\u{e9} apple123 \u{4e2d}\u{6587}apple \u{4e2d}\u{6587}\t123 \u{e9} e\u{301}\n\u{1f600}",
        ),
        (
            "snapshot-0244",
            "Messrs. p.m. a lot a lottery puldsm",
            0,
            "[Messrs]. [p].m. \u{e5} lot \u{e5} lotte\u{30a}r\u{1e8f} [puldsm]",
        ),
        (
            "snapshot-0245",
            "Messrs. p.m. a lot a lottery puldsm",
            1000,
            "[Messrs]. [p].m. a lot a lotte\u{30a}r\u{1e8f} [puldsm]",
        ),
        (
            "snapshot-0246",
            "Messrs. p.m. a lot a lottery puldsm",
            5000,
            "[Messrs]. [p].m. a lot a lotte\u{30a}r\u{1e8f} [puldsm]",
        ),
        (
            "snapshot-0247",
            "  Abandon\t  the (apple).\n\nThe book.  ",
            0,
            "  \u{c5}bando\u{30a}n\t  \u{1e6b}h\u{113} (apple).\n\n\u{1e6a}he\u{30a} book.  ",
        ),
        (
            "snapshot-0248",
            "  Abandon\t  the (apple).\n\nThe book.  ",
            1000,
            "  \u{c5}bando\u{30a}n\t  the (apple).\n\nThe book.  ",
        ),
        (
            "snapshot-0249",
            "  Abandon\t  the (apple).\n\nThe book.  ",
            5000,
            "  Abandon\t  the (apple).\n\nThe book.  ",
        ),
        ("snapshot-0250", "", 0, ""),
        ("snapshot-0251", "", 1000, ""),
        ("snapshot-0252", "", 5000, ""),
        (
            "snapshot-0253",
            "Abandon the book.",
            0,
            "\u{c5}bando\u{30a}n \u{1e6b}he\u{30a} book.",
        ),
        (
            "snapshot-0254",
            "the book abandon tail",
            1,
            "the book \u{e5}bando\u{30a}n t\u{101}il",
        ),
        (
            "snapshot-0255",
            "the book abandon tail",
            29,
            "the book \u{e5}bando\u{30a}n t\u{101}il",
        ),
        (
            "snapshot-0256",
            "the book abandon tail",
            30,
            "the book \u{e5}bando\u{30a}n t\u{101}il",
        ),
        (
            "snapshot-0257",
            "the book abandon tail",
            31,
            "the book \u{e5}bando\u{30a}n t\u{101}il",
        ),
        (
            "snapshot-0258",
            "the book abandon tail",
            4999,
            "the book abandon tail",
        ),
        (
            "snapshot-0259",
            "the book abandon tail",
            5001,
            "the book abandon tail",
        ),
        (
            "snapshot-0260",
            "the book abandon tail",
            5062,
            "the book abandon tail",
        ),
        (
            "snapshot-0261",
            "the book abandon tail",
            9223372036854775807,
            "the book abandon tail",
        ),
        (
            "frequency-curated-01-0",
            "the eight hundred apple the one hundred apple the a.m. apple the a.k.a. apple",
            0,
            "\u{1e6b}h\u{113} \u{e8}i\u{1d558}\u{1d559}t h\u{fb}ndre\u{30a}d apple \u{1e6b}h\u{113} \u{f4}ne h\u{fb}ndre\u{30a}d apple \u{1e6b}h\u{113} \u{e5}.m. apple \u{1e6b}h\u{113} \u{e5}.[k].\u{e5}. apple",
        ),
        (
            "frequency-curated-01-1",
            "the eight hundred apple the one hundred apple the a.m. apple the a.k.a. apple",
            1,
            "the \u{e8}i\u{1d558}\u{1d559}t h\u{fb}ndre\u{30a}d apple the \u{f4}ne h\u{fb}ndre\u{30a}d apple the \u{e5}.m. apple the \u{e5}.[k].\u{e5}. apple",
        ),
        (
            "frequency-curated-01-29",
            "the eight hundred apple the one hundred apple the a.m. apple the a.k.a. apple",
            29,
            "the \u{e8}i\u{1d558}\u{1d559}t h\u{fb}ndre\u{30a}d apple the one h\u{fb}ndre\u{30a}d apple the a.m. apple the a.[k].a. apple",
        ),
        (
            "frequency-curated-01-30",
            "the eight hundred apple the one hundred apple the a.m. apple the a.k.a. apple",
            30,
            "the \u{e8}i\u{1d558}\u{1d559}t h\u{fb}ndre\u{30a}d apple the one h\u{fb}ndre\u{30a}d apple the a.m. apple the a.[k].a. apple",
        ),
        (
            "frequency-curated-01-31",
            "the eight hundred apple the one hundred apple the a.m. apple the a.k.a. apple",
            31,
            "the \u{e8}i\u{1d558}\u{1d559}t h\u{fb}ndre\u{30a}d apple the one h\u{fb}ndre\u{30a}d apple the a.m. apple the a.[k].a. apple",
        ),
        (
            "frequency-curated-01-1000",
            "the eight hundred apple the one hundred apple the a.m. apple the a.k.a. apple",
            1000,
            "the \u{e8}i\u{1d558}\u{1d559}t hundred apple the one hundred apple the a.m. apple the a.[k].a. apple",
        ),
        (
            "frequency-curated-01-4999",
            "the eight hundred apple the one hundred apple the a.m. apple the a.k.a. apple",
            4999,
            "the eight hundred apple the one hundred apple the a.m. apple the a.[k].a. apple",
        ),
        (
            "frequency-curated-01-5000",
            "the eight hundred apple the one hundred apple the a.m. apple the a.k.a. apple",
            5000,
            "the eight hundred apple the one hundred apple the a.m. apple the a.[k].a. apple",
        ),
        (
            "frequency-curated-01-5001",
            "the eight hundred apple the one hundred apple the a.m. apple the a.k.a. apple",
            5001,
            "the eight hundred apple the one hundred apple the a.m. apple the a.[k].a. apple",
        ),
        (
            "frequency-curated-01-5062",
            "the eight hundred apple the one hundred apple the a.m. apple the a.k.a. apple",
            5062,
            "the eight hundred apple the one hundred apple the a.m. apple the a.[k].a. apple",
        ),
        (
            "frequency-curated-01-9223372036854775807",
            "the eight hundred apple the one hundred apple the a.m. apple the a.k.a. apple",
            9223372036854775807,
            "the eight hundred apple the one hundred apple the a.m. apple the a.[k].a. apple",
        ),
        (
            "frequency-curated-02-0",
            "the one thousand one hundred apple one thousand one hundred one thousand",
            0,
            "\u{1e6b}h\u{113} \u{f4}ne th\u{f2}u\u{1e61}\u{e5}nd \u{f4}ne h\u{fb}ndre\u{30a}d apple \u{f4}ne th\u{f2}u\u{1e61}\u{e5}nd \u{f4}ne h\u{fb}ndre\u{30a}d \u{f4}ne th\u{f2}u\u{1e61}\u{e5}nd",
        ),
        (
            "frequency-curated-02-1",
            "the one thousand one hundred apple one thousand one hundred one thousand",
            1,
            "the \u{f4}ne th\u{f2}u\u{1e61}\u{e5}nd \u{f4}ne h\u{fb}ndre\u{30a}d apple \u{f4}ne th\u{f2}u\u{1e61}\u{e5}nd \u{f4}ne h\u{fb}ndre\u{30a}d \u{f4}ne th\u{f2}u\u{1e61}\u{e5}nd",
        ),
        (
            "frequency-curated-02-29",
            "the one thousand one hundred apple one thousand one hundred one thousand",
            29,
            "the one th\u{f2}u\u{1e61}\u{e5}nd one h\u{fb}ndre\u{30a}d apple one th\u{f2}u\u{1e61}\u{e5}nd one h\u{fb}ndre\u{30a}d one th\u{f2}u\u{1e61}\u{e5}nd",
        ),
        (
            "frequency-curated-02-30",
            "the one thousand one hundred apple one thousand one hundred one thousand",
            30,
            "the one th\u{f2}u\u{1e61}\u{e5}nd one h\u{fb}ndre\u{30a}d apple one th\u{f2}u\u{1e61}\u{e5}nd one h\u{fb}ndre\u{30a}d one th\u{f2}u\u{1e61}\u{e5}nd",
        ),
        (
            "frequency-curated-02-31",
            "the one thousand one hundred apple one thousand one hundred one thousand",
            31,
            "the one th\u{f2}u\u{1e61}\u{e5}nd one h\u{fb}ndre\u{30a}d apple one th\u{f2}u\u{1e61}\u{e5}nd one h\u{fb}ndre\u{30a}d one th\u{f2}u\u{1e61}\u{e5}nd",
        ),
        (
            "frequency-curated-02-1000",
            "the one thousand one hundred apple one thousand one hundred one thousand",
            1000,
            "the one thousand one hundred apple one thousand one hundred one thousand",
        ),
        (
            "frequency-curated-02-4999",
            "the one thousand one hundred apple one thousand one hundred one thousand",
            4999,
            "the one thousand one hundred apple one thousand one hundred one thousand",
        ),
        (
            "frequency-curated-02-5000",
            "the one thousand one hundred apple one thousand one hundred one thousand",
            5000,
            "the one thousand one hundred apple one thousand one hundred one thousand",
        ),
        (
            "frequency-curated-02-5001",
            "the one thousand one hundred apple one thousand one hundred one thousand",
            5001,
            "the one thousand one hundred apple one thousand one hundred one thousand",
        ),
        (
            "frequency-curated-02-5062",
            "the one thousand one hundred apple one thousand one hundred one thousand",
            5062,
            "the one thousand one hundred apple one thousand one hundred one thousand",
        ),
        (
            "frequency-curated-02-9223372036854775807",
            "the one thousand one hundred apple one thousand one hundred one thousand",
            9223372036854775807,
            "the one thousand one hundred apple one thousand one hundred one thousand",
        ),
        (
            "frequency-curated-03-0",
            "Messrs. messrs. Mr. mr. Mmes. Mrs. p.m. A.M. a/k/a a.k.a.",
            0,
            "[Messrs]. [messrs]. Mr. [mr]. [Mmes]. Mrs. [p].m. \u{c5}.M. \u{e5}/[k]/\u{e5} \u{e5}.[k].\u{e5}.",
        ),
        (
            "frequency-curated-03-1",
            "Messrs. messrs. Mr. mr. Mmes. Mrs. p.m. A.M. a/k/a a.k.a.",
            1,
            "[Messrs]. [messrs]. Mr. [mr]. [Mmes]. Mrs. [p].m. \u{c5}.M. \u{e5}/[k]/\u{e5} \u{e5}.[k].\u{e5}.",
        ),
        (
            "frequency-curated-03-29",
            "Messrs. messrs. Mr. mr. Mmes. Mrs. p.m. A.M. a/k/a a.k.a.",
            29,
            "[Messrs]. [messrs]. Mr. [mr]. [Mmes]. Mrs. [p].m. A.M. a/[k]/a a.[k].a.",
        ),
        (
            "frequency-curated-03-30",
            "Messrs. messrs. Mr. mr. Mmes. Mrs. p.m. A.M. a/k/a a.k.a.",
            30,
            "[Messrs]. [messrs]. Mr. [mr]. [Mmes]. Mrs. [p].m. A.M. a/[k]/a a.[k].a.",
        ),
        (
            "frequency-curated-03-31",
            "Messrs. messrs. Mr. mr. Mmes. Mrs. p.m. A.M. a/k/a a.k.a.",
            31,
            "[Messrs]. [messrs]. Mr. [mr]. [Mmes]. Mrs. [p].m. A.M. a/[k]/a a.[k].a.",
        ),
        (
            "frequency-curated-03-1000",
            "Messrs. messrs. Mr. mr. Mmes. Mrs. p.m. A.M. a/k/a a.k.a.",
            1000,
            "[Messrs]. [messrs]. Mr. [mr]. [Mmes]. Mrs. [p].m. A.M. a/[k]/a a.[k].a.",
        ),
        (
            "frequency-curated-03-4999",
            "Messrs. messrs. Mr. mr. Mmes. Mrs. p.m. A.M. a/k/a a.k.a.",
            4999,
            "[Messrs]. [messrs]. Mr. mr. [Mmes]. Mrs. [p].m. A.M. a/[k]/a a.[k].a.",
        ),
        (
            "frequency-curated-03-5000",
            "Messrs. messrs. Mr. mr. Mmes. Mrs. p.m. A.M. a/k/a a.k.a.",
            5000,
            "[Messrs]. [messrs]. Mr. mr. [Mmes]. Mrs. [p].m. A.M. a/[k]/a a.[k].a.",
        ),
        (
            "frequency-curated-03-5001",
            "Messrs. messrs. Mr. mr. Mmes. Mrs. p.m. A.M. a/k/a a.k.a.",
            5001,
            "[Messrs]. [messrs]. Mr. mr. [Mmes]. Mrs. [p].m. A.M. a/[k]/a a.[k].a.",
        ),
        (
            "frequency-curated-03-5062",
            "Messrs. messrs. Mr. mr. Mmes. Mrs. p.m. A.M. a/k/a a.k.a.",
            5062,
            "[Messrs]. [messrs]. Mr. mr. [Mmes]. Mrs. [p].m. A.M. a/[k]/a a.[k].a.",
        ),
        (
            "frequency-curated-03-9223372036854775807",
            "Messrs. messrs. Mr. mr. Mmes. Mrs. p.m. A.M. a/k/a a.k.a.",
            9223372036854775807,
            "[Messrs]. [messrs]. Mr. mr. [Mmes]. Mrs. [p].m. A.M. a/[k]/a a.[k].a.",
        ),
        (
            "frequency-curated-04-0",
            "winded ; wind winded; wind winded ; WIND winded ; winded non- non-stop",
            0,
            "wind\u{117}d ; wind wind\u{117}d; wind wind\u{117}d ; WIND wind\u{117}d ; wind\u{117}d non- non-stop",
        ),
        (
            "frequency-curated-04-1",
            "winded ; wind winded; wind winded ; WIND winded ; winded non- non-stop",
            1,
            "wind\u{117}d ; wind wind\u{117}d; wind wind\u{117}d ; WIND wind\u{117}d ; wind\u{117}d non- non-stop",
        ),
        (
            "frequency-curated-04-29",
            "winded ; wind winded; wind winded ; WIND winded ; winded non- non-stop",
            29,
            "wind\u{117}d ; wind wind\u{117}d; wind wind\u{117}d ; WIND wind\u{117}d ; wind\u{117}d non- non-stop",
        ),
        (
            "frequency-curated-04-30",
            "winded ; wind winded; wind winded ; WIND winded ; winded non- non-stop",
            30,
            "wind\u{117}d ; wind wind\u{117}d; wind wind\u{117}d ; WIND wind\u{117}d ; wind\u{117}d non- non-stop",
        ),
        (
            "frequency-curated-04-31",
            "winded ; wind winded; wind winded ; WIND winded ; winded non- non-stop",
            31,
            "wind\u{117}d ; wind wind\u{117}d; wind wind\u{117}d ; WIND wind\u{117}d ; wind\u{117}d non- non-stop",
        ),
        (
            "frequency-curated-04-1000",
            "winded ; wind winded; wind winded ; WIND winded ; winded non- non-stop",
            1000,
            "wind\u{117}d ; wind wind\u{117}d; wind wind\u{117}d ; WIND wind\u{117}d ; wind\u{117}d non- non-stop",
        ),
        (
            "frequency-curated-04-4999",
            "winded ; wind winded; wind winded ; WIND winded ; winded non- non-stop",
            4999,
            "winded ; wind winded; wind winded ; WIND winded ; winded non- non-stop",
        ),
        (
            "frequency-curated-04-5000",
            "winded ; wind winded; wind winded ; WIND winded ; winded non- non-stop",
            5000,
            "winded ; wind winded; wind winded ; WIND winded ; winded non- non-stop",
        ),
        (
            "frequency-curated-04-5001",
            "winded ; wind winded; wind winded ; WIND winded ; winded non- non-stop",
            5001,
            "winded ; wind winded; wind winded ; WIND winded ; winded non- non-stop",
        ),
        (
            "frequency-curated-04-5062",
            "winded ; wind winded; wind winded ; WIND winded ; winded non- non-stop",
            5062,
            "winded ; wind winded; wind winded ; WIND winded ; winded non- non-stop",
        ),
        (
            "frequency-curated-04-9223372036854775807",
            "winded ; wind winded; wind winded ; WIND winded ; winded non- non-stop",
            9223372036854775807,
            "winded ; wind winded; wind winded ; WIND winded ; winded non- non-stop",
        ),
        (
            "frequency-curated-05-0",
            "ain't aren't can't don't doesn't didn't I'm I've you're they're we'll won't",
            0,
            "[ain't] \u{e0}r\u{1d556}n't can't don't d\u{f4}\u{1d556}\u{1e61}n't didn't I'm \u{12a}'ve yo\u{16b}'re \u{1e6b}h\u{e8}y're w\u{113}'ll w\u{f4}n't",
        ),
        (
            "frequency-curated-05-1",
            "ain't aren't can't don't doesn't didn't I'm I've you're they're we'll won't",
            1,
            "[ain't] \u{e0}r\u{1d556}n't can't don't d\u{f4}\u{1d556}\u{1e61}n't didn't I'm \u{12a}'ve yo\u{16b}'re \u{1e6b}h\u{e8}y're w\u{113}'ll w\u{f4}n't",
        ),
        (
            "frequency-curated-05-29",
            "ain't aren't can't don't doesn't didn't I'm I've you're they're we'll won't",
            29,
            "ain't aren't can't don't doesn't didn't I'm I've you're they're we'll w\u{f4}n't",
        ),
        (
            "frequency-curated-05-30",
            "ain't aren't can't don't doesn't didn't I'm I've you're they're we'll won't",
            30,
            "ain't aren't can't don't doesn't didn't I'm I've you're they're we'll w\u{f4}n't",
        ),
        (
            "frequency-curated-05-31",
            "ain't aren't can't don't doesn't didn't I'm I've you're they're we'll won't",
            31,
            "ain't aren't can't don't doesn't didn't I'm I've you're they're we'll w\u{f4}n't",
        ),
        (
            "frequency-curated-05-1000",
            "ain't aren't can't don't doesn't didn't I'm I've you're they're we'll won't",
            1000,
            "ain't aren't can't don't doesn't didn't I'm I've you're they're we'll won't",
        ),
        (
            "frequency-curated-05-4999",
            "ain't aren't can't don't doesn't didn't I'm I've you're they're we'll won't",
            4999,
            "ain't aren't can't don't doesn't didn't I'm I've you're they're we'll won't",
        ),
        (
            "frequency-curated-05-5000",
            "ain't aren't can't don't doesn't didn't I'm I've you're they're we'll won't",
            5000,
            "ain't aren't can't don't doesn't didn't I'm I've you're they're we'll won't",
        ),
        (
            "frequency-curated-05-5001",
            "ain't aren't can't don't doesn't didn't I'm I've you're they're we'll won't",
            5001,
            "ain't aren't can't don't doesn't didn't I'm I've you're they're we'll won't",
        ),
        (
            "frequency-curated-05-5062",
            "ain't aren't can't don't doesn't didn't I'm I've you're they're we'll won't",
            5062,
            "ain't aren't can't don't doesn't didn't I'm I've you're they're we'll won't",
        ),
        (
            "frequency-curated-05-9223372036854775807",
            "ain't aren't can't don't doesn't didn't I'm I've you're they're we'll won't",
            9223372036854775807,
            "ain't aren't can't don't doesn't didn't I'm I've you're they're we'll won't",
        ),
        (
            "frequency-curated-06-0",
            "walk walks walked walking study studies studied studying abandon abandoned abandoning",
            0,
            "w\u{e3}lk w\u{e3}lks w\u{e3}lk\u{1d556}\u{1e0b} w\u{e3}lking st\u{fb}d\u{1e8f} st\u{fb}di\u{1d556}\u{1e61} st\u{fb}di\u{1d556}d st\u{fb}d\u{1e8f}ing \u{e5}bando\u{30a}n \u{e5}bando\u{30a}n\u{1d556}d \u{e5}bando\u{30a}ning",
        ),
        (
            "frequency-curated-06-1",
            "walk walks walked walking study studies studied studying abandon abandoned abandoning",
            1,
            "w\u{e3}lk w\u{e3}lks w\u{e3}lk\u{1d556}\u{1e0b} w\u{e3}lking st\u{fb}d\u{1e8f} st\u{fb}di\u{1d556}\u{1e61} st\u{fb}di\u{1d556}d st\u{fb}d\u{1e8f}ing \u{e5}bando\u{30a}n \u{e5}bando\u{30a}n\u{1d556}d \u{e5}bando\u{30a}ning",
        ),
        (
            "frequency-curated-06-29",
            "walk walks walked walking study studies studied studying abandon abandoned abandoning",
            29,
            "w\u{e3}lk w\u{e3}lks w\u{e3}lk\u{1d556}\u{1e0b} w\u{e3}lking st\u{fb}d\u{1e8f} st\u{fb}di\u{1d556}\u{1e61} st\u{fb}di\u{1d556}d st\u{fb}d\u{1e8f}ing \u{e5}bando\u{30a}n \u{e5}bando\u{30a}n\u{1d556}d \u{e5}bando\u{30a}ning",
        ),
        (
            "frequency-curated-06-30",
            "walk walks walked walking study studies studied studying abandon abandoned abandoning",
            30,
            "w\u{e3}lk w\u{e3}lks w\u{e3}lk\u{1d556}\u{1e0b} w\u{e3}lking st\u{fb}d\u{1e8f} st\u{fb}di\u{1d556}\u{1e61} st\u{fb}di\u{1d556}d st\u{fb}d\u{1e8f}ing \u{e5}bando\u{30a}n \u{e5}bando\u{30a}n\u{1d556}d \u{e5}bando\u{30a}ning",
        ),
        (
            "frequency-curated-06-31",
            "walk walks walked walking study studies studied studying abandon abandoned abandoning",
            31,
            "w\u{e3}lk w\u{e3}lks w\u{e3}lk\u{1d556}\u{1e0b} w\u{e3}lking st\u{fb}d\u{1e8f} st\u{fb}di\u{1d556}\u{1e61} st\u{fb}di\u{1d556}d st\u{fb}d\u{1e8f}ing \u{e5}bando\u{30a}n \u{e5}bando\u{30a}n\u{1d556}d \u{e5}bando\u{30a}ning",
        ),
        (
            "frequency-curated-06-1000",
            "walk walks walked walking study studies studied studying abandon abandoned abandoning",
            1000,
            "walk walks walked walking study studies studied studying \u{e5}bando\u{30a}n \u{e5}bando\u{30a}n\u{1d556}d \u{e5}bando\u{30a}ning",
        ),
        (
            "frequency-curated-06-4999",
            "walk walks walked walking study studies studied studying abandon abandoned abandoning",
            4999,
            "walk walks walked walking study studies studied studying abandon abandoned abandoning",
        ),
        (
            "frequency-curated-06-5000",
            "walk walks walked walking study studies studied studying abandon abandoned abandoning",
            5000,
            "walk walks walked walking study studies studied studying abandon abandoned abandoning",
        ),
        (
            "frequency-curated-06-5001",
            "walk walks walked walking study studies studied studying abandon abandoned abandoning",
            5001,
            "walk walks walked walking study studies studied studying abandon abandoned abandoning",
        ),
        (
            "frequency-curated-06-5062",
            "walk walks walked walking study studies studied studying abandon abandoned abandoning",
            5062,
            "walk walks walked walking study studies studied studying abandon abandoned abandoning",
        ),
        (
            "frequency-curated-06-9223372036854775807",
            "walk walks walked walking study studies studied studying abandon abandoned abandoning",
            9223372036854775807,
            "walk walks walked walking study studies studied studying abandon abandoned abandoning",
        ),
        (
            "frequency-curated-07-0",
            "the book abandon tail THE BOOK ABANDON TAIL",
            0,
            "\u{1e6b}he\u{30a} book \u{e5}bando\u{30a}n t\u{101}il \u{1e6a}HE\u{30a} BOOK \u{c5}BANDO\u{30a}N T\u{100}IL",
        ),
        (
            "frequency-curated-07-1",
            "the book abandon tail THE BOOK ABANDON TAIL",
            1,
            "the book \u{e5}bando\u{30a}n t\u{101}il THE BOOK \u{c5}BANDO\u{30a}N T\u{100}IL",
        ),
        (
            "frequency-curated-07-29",
            "the book abandon tail THE BOOK ABANDON TAIL",
            29,
            "the book \u{e5}bando\u{30a}n t\u{101}il THE BOOK \u{c5}BANDO\u{30a}N T\u{100}IL",
        ),
        (
            "frequency-curated-07-30",
            "the book abandon tail THE BOOK ABANDON TAIL",
            30,
            "the book \u{e5}bando\u{30a}n t\u{101}il THE BOOK \u{c5}BANDO\u{30a}N T\u{100}IL",
        ),
        (
            "frequency-curated-07-31",
            "the book abandon tail THE BOOK ABANDON TAIL",
            31,
            "the book \u{e5}bando\u{30a}n t\u{101}il THE BOOK \u{c5}BANDO\u{30a}N T\u{100}IL",
        ),
        (
            "frequency-curated-07-1000",
            "the book abandon tail THE BOOK ABANDON TAIL",
            1000,
            "the book \u{e5}bando\u{30a}n t\u{101}il THE BOOK \u{c5}BANDO\u{30a}N T\u{100}IL",
        ),
        (
            "frequency-curated-07-4999",
            "the book abandon tail THE BOOK ABANDON TAIL",
            4999,
            "the book abandon tail THE BOOK ABANDON TAIL",
        ),
        (
            "frequency-curated-07-5000",
            "the book abandon tail THE BOOK ABANDON TAIL",
            5000,
            "the book abandon tail THE BOOK ABANDON TAIL",
        ),
        (
            "frequency-curated-07-5001",
            "the book abandon tail THE BOOK ABANDON TAIL",
            5001,
            "the book abandon tail THE BOOK ABANDON TAIL",
        ),
        (
            "frequency-curated-07-5062",
            "the book abandon tail THE BOOK ABANDON TAIL",
            5062,
            "the book abandon tail THE BOOK ABANDON TAIL",
        ),
        (
            "frequency-curated-07-9223372036854775807",
            "the book abandon tail THE BOOK ABANDON TAIL",
            9223372036854775807,
            "the book abandon tail THE BOOK ABANDON TAIL",
        ),
        (
            "frequency-curated-08-0",
            "\u{4e2d}\u{6587} 123 911 9-1-1 \u{1f600} e\u{301}",
            0,
            "\u{4e2d}\u{6587} 123 911 9-1-1 \u{1f600} e\u{301}",
        ),
        (
            "frequency-curated-08-1",
            "\u{4e2d}\u{6587} 123 911 9-1-1 \u{1f600} e\u{301}",
            1,
            "\u{4e2d}\u{6587} 123 911 9-1-1 \u{1f600} e\u{301}",
        ),
        (
            "frequency-curated-08-29",
            "\u{4e2d}\u{6587} 123 911 9-1-1 \u{1f600} e\u{301}",
            29,
            "\u{4e2d}\u{6587} 123 911 9-1-1 \u{1f600} e\u{301}",
        ),
        (
            "frequency-curated-08-30",
            "\u{4e2d}\u{6587} 123 911 9-1-1 \u{1f600} e\u{301}",
            30,
            "\u{4e2d}\u{6587} 123 911 9-1-1 \u{1f600} e\u{301}",
        ),
        (
            "frequency-curated-08-31",
            "\u{4e2d}\u{6587} 123 911 9-1-1 \u{1f600} e\u{301}",
            31,
            "\u{4e2d}\u{6587} 123 911 9-1-1 \u{1f600} e\u{301}",
        ),
        (
            "frequency-curated-08-1000",
            "\u{4e2d}\u{6587} 123 911 9-1-1 \u{1f600} e\u{301}",
            1000,
            "\u{4e2d}\u{6587} 123 911 9-1-1 \u{1f600} e\u{301}",
        ),
        (
            "frequency-curated-08-4999",
            "\u{4e2d}\u{6587} 123 911 9-1-1 \u{1f600} e\u{301}",
            4999,
            "\u{4e2d}\u{6587} 123 911 9-1-1 \u{1f600} e\u{301}",
        ),
        (
            "frequency-curated-08-5000",
            "\u{4e2d}\u{6587} 123 911 9-1-1 \u{1f600} e\u{301}",
            5000,
            "\u{4e2d}\u{6587} 123 911 9-1-1 \u{1f600} e\u{301}",
        ),
        (
            "frequency-curated-08-5001",
            "\u{4e2d}\u{6587} 123 911 9-1-1 \u{1f600} e\u{301}",
            5001,
            "\u{4e2d}\u{6587} 123 911 9-1-1 \u{1f600} e\u{301}",
        ),
        (
            "frequency-curated-08-5062",
            "\u{4e2d}\u{6587} 123 911 9-1-1 \u{1f600} e\u{301}",
            5062,
            "\u{4e2d}\u{6587} 123 911 9-1-1 \u{1f600} e\u{301}",
        ),
        (
            "frequency-curated-08-9223372036854775807",
            "\u{4e2d}\u{6587} 123 911 9-1-1 \u{1f600} e\u{301}",
            9223372036854775807,
            "\u{4e2d}\u{6587} 123 911 9-1-1 \u{1f600} e\u{301}",
        ),
        ("frequency-curated-09-0", "", 0, ""),
        ("frequency-curated-09-1", "", 1, ""),
        ("frequency-curated-09-29", "", 29, ""),
        ("frequency-curated-09-30", "", 30, ""),
        ("frequency-curated-09-31", "", 31, ""),
        ("frequency-curated-09-1000", "", 1000, ""),
        ("frequency-curated-09-4999", "", 4999, ""),
        ("frequency-curated-09-5000", "", 5000, ""),
        ("frequency-curated-09-5001", "", 5001, ""),
        ("frequency-curated-09-5062", "", 5062, ""),
        (
            "frequency-curated-09-9223372036854775807",
            "",
            9223372036854775807,
            "",
        ),
        (
            "frequency-curated-10-0",
            "\t 911 9-1-1\n",
            0,
            "\t 911 9-1-1\n",
        ),
        (
            "frequency-curated-10-1",
            "\t 911 9-1-1\n",
            1,
            "\t 911 9-1-1\n",
        ),
        (
            "frequency-curated-10-29",
            "\t 911 9-1-1\n",
            29,
            "\t 911 9-1-1\n",
        ),
        (
            "frequency-curated-10-30",
            "\t 911 9-1-1\n",
            30,
            "\t 911 9-1-1\n",
        ),
        (
            "frequency-curated-10-31",
            "\t 911 9-1-1\n",
            31,
            "\t 911 9-1-1\n",
        ),
        (
            "frequency-curated-10-1000",
            "\t 911 9-1-1\n",
            1000,
            "\t 911 9-1-1\n",
        ),
        (
            "frequency-curated-10-4999",
            "\t 911 9-1-1\n",
            4999,
            "\t 911 9-1-1\n",
        ),
        (
            "frequency-curated-10-5000",
            "\t 911 9-1-1\n",
            5000,
            "\t 911 9-1-1\n",
        ),
        (
            "frequency-curated-10-5001",
            "\t 911 9-1-1\n",
            5001,
            "\t 911 9-1-1\n",
        ),
        (
            "frequency-curated-10-5062",
            "\t 911 9-1-1\n",
            5062,
            "\t 911 9-1-1\n",
        ),
        (
            "frequency-curated-10-9223372036854775807",
            "\t 911 9-1-1\n",
            9223372036854775807,
            "\t 911 9-1-1\n",
        ),
    ];
    for &(identifier, text, threshold, expected) in cases {
        assert_eq!(
            lingose::annotate_ips_skip(text, threshold).unwrap(),
            expected,
            "{identifier}"
        );
        if threshold == 0 {
            assert_eq!(
                lingose::annotate_ips(text).unwrap(),
                expected,
                "{identifier}/default"
            );
        }
    }
}

#[test]
fn pinned_python_value_errors_map_to_invalid_arguments() {
    let cases: &[PublicCase<'_>] = &[
        ("snapshot-0264", "\0", 0, "text"),
        ("snapshot-0268", "apple", -1, "skip_top"),
    ];
    for &(identifier, text, threshold, parameter) in cases {
        assert!(
            matches!(lingose::annotate_ips_skip(text, threshold),
            Err(lingose::Error::InvalidArgument { parameter: found, .. }) if found == parameter),
            "{identifier}"
        );
    }
}
