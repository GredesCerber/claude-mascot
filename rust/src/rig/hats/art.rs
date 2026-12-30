//! The holiday hats, from the crown down to the brim: 16 cells wide, 8 high,
//! for a pet that looks to the right.
use super::{Colors, Holiday};

/// Rows of cells, and the color of every letter in them.
pub(super) type Look = (&'static [&'static str; 8], Colors<'static>);

/// Three for every holiday: which one a pet wears goes by its number.
pub(super) fn looks(holiday: Holiday) -> [Look; 3] {
    match holiday {
        Holiday::NewYear => [ANTLERS, SANTA, BOBBLE],
        Holiday::Valentine => [BERET, HEARTS, BOW],
        Holiday::WomensDay => [TULIPS, WREATH, SUN_HAT],
        Holiday::AprilFools => [SAUCEPAN, JESTER, CLOWN],
        Holiday::SpaceFlight => [SATURN, ROCKET, ANTENNAE],
        Holiday::EarthDay => [TREE, SPROUT, GLOBE],
        Holiday::ChildrensDay => [PARTY, PROPELLER, PAPER_BOAT],
        Holiday::TeachersDay => [APPLE, GRADUATE, BOOKS],
        Holiday::Halloween => [BAT, WITCH, PUMPKIN],
    }
}

// New Year.
const ANTLERS: Look = (
    &[
        "A..A........A..A",
        "AA.A........A.AA",
        ".AAA........AAA.",
        "..AA........AA..",
        "..DAA......AAD..",
        "...DA......AD...",
        "..RRRRRRRRRRRR..",
        "..CCCCCCCCCCCC..",
    ],
    &[
        (b'A', 0x9A6A43),
        (b'D', 0x74492A),
        (b'R', 0xD8343E),
        (b'C', 0xA82330),
    ],
);
const SANTA: Look = (
    &[
        ".....RRRR.......",
        "WWW.RRRRRR......",
        "WWWRRRRRRRR.....",
        "WWW.DRRRRRRR....",
        ".....DRRRRRRR...",
        "....DDRRRRRRR...",
        ".WWWWWWWWWWWWWW.",
        ".SWWWWWWWWWWWWS.",
    ],
    &[
        (b'R', 0xD8343E),
        (b'D', 0xA82330),
        (b'W', 0xFFFFFF),
        (b'S', 0xD5DEEA),
    ],
);
const BOBBLE: Look = (
    &[
        "......WWWW......",
        "......WWWS......",
        "....BBBBBBBB....",
        "...BBBBBBBBBB...",
        "..YYYYYYYYYYYY..",
        "..BBBBBBBBBBBD..",
        ".LDLDLDLDLDLDLD.",
        ".LDLDLDLDLDLDLD.",
    ],
    &[
        (b'B', 0x3B9A5C),
        (b'D', 0x2B7344),
        (b'L', 0x74C58D),
        (b'Y', 0xE5484D),
        (b'W', 0xFFFFFF),
        (b'S', 0xD5DEEA),
    ],
);

// Valentine's Day.
const BERET: Look = (
    &[
        "................",
        ".......PP.......",
        "....PPPPPPPP....",
        "..PPPPRRPRRPPP..",
        ".PPPPPRRRRRPPPP.",
        ".PPPPPPRRRPPPPP.",
        "..DPPPPPRPPPPD..",
        "...DDDDDDDDDD...",
    ],
    &[(b'P', 0xF7A8C4), (b'R', 0xE5394B), (b'D', 0xD9799D)],
);
const HEARTS: Look = (
    &[
        "RR.RR.....PP.PP.",
        "RRRRR.....PPPPP.",
        "RHRRR.....PWPPP.",
        ".RRR.......PPP..",
        "..R.........P...",
        "..SS.......SS...",
        "...SS.....SS....",
        "..BBBBBBBBBBBB..",
    ],
    &[
        (b'R', 0xE5394B),
        (b'H', 0xFF9AA5),
        (b'P', 0xF27BA5),
        (b'W', 0xFFD3E2),
        (b'S', 0xB9C2CE),
        (b'B', 0xC42B45),
    ],
);
const BOW: Look = (
    &[
        "................",
        ".RRRR......RRRR.",
        ".RRRRRR..RRRRRR.",
        ".RHRRRRDDRRRRHR.",
        ".RHRRRRDDRRRRHR.",
        ".RRRRRR..RRRRRR.",
        ".RRRR......RRRR.",
        "..BBBBBBBBBBBB..",
    ],
    &[
        (b'R', 0xE5394B),
        (b'H', 0xFF9AA5),
        (b'D', 0xA82330),
        (b'B', 0xC42B45),
    ],
);

// Women's Day.
const TULIPS: Look = (
    &[
        "..R.R.P.P.Y.Y...",
        "..RRR.PPP.YYY...",
        "..RRR.PPP.YYY...",
        "...G...G...G....",
        ".G.G.G.G.G.G.G..",
        ".GGG.GGG.GGG.G..",
        "..WWWWWWWWWWWW..",
        "..DDDDDDDDDDDD..",
    ],
    &[
        (b'R', 0xE5484D),
        (b'P', 0xF27BA5),
        (b'Y', 0xFFD257),
        (b'G', 0x4FA65F),
        (b'W', 0xFFFFFF),
        (b'D', 0xD5DEEA),
    ],
);
const WREATH: Look = (
    &[
        "................",
        "...PP......PP...",
        "..PYYP.TT.PYYP..",
        ".WWPPGTYYTGPPWW.",
        "WYYWGGTYYTGGWYYW",
        "WYYWGGGTTGGGWYYW",
        ".WWGDGGGGGGDGWW.",
        "..GGGDGGGGDGGG..",
    ],
    &[
        (b'P', 0xF27BA5),
        (b'Y', 0xFFD257),
        (b'T', 0xE5484D),
        (b'W', 0xFFFFFF),
        (b'G', 0x4FA65F),
        (b'D', 0x357D45),
    ],
);
const SUN_HAT: Look = (
    &[
        "................",
        "....SSSSSSSS....",
        "...SSSSSSSSSS...",
        "...SSSSSSSSPPS..",
        "...RRRRRRRPYYP..",
        "...RRRRRRRPYYP..",
        "SSSSSSSSSSSPPSSS",
        ".DDDDDDDDDDDDDD.",
    ],
    &[
        (b'S', 0xF3D78A),
        (b'D', 0xD8B561),
        (b'R', 0xE5484D),
        (b'P', 0xFFFFFF),
        (b'Y', 0xFFD257),
    ],
);

// April Fools' Day.
const SAUCEPAN: Look = (
    &[
        "................",
        "......BBBB......",
        "..SSSSSSSSSS....",
        "..SHSSSSSSSS....",
        "..SHSSSSSSSSBBBB",
        "..SHSSSSSSSSBBBB",
        "..SHSSSSSSSS....",
        ".DDDDDDDDDDDD...",
    ],
    &[
        (b'S', 0x9AA5B4),
        (b'H', 0xD5DEEA),
        (b'D', 0x6E7A8A),
        (b'B', 0x4A4F5A),
    ],
);
const JESTER: Look = (
    &[
        "YY............YY",
        "YY.RR......BB.YY",
        ".RRRRR....BBBBB.",
        ".RRRRRR..BBBBBB.",
        "...RRRRRBBBBBB..",
        "....RRRRBBBBB...",
        "..YYYYYYYYYYYY..",
        "..GGGGGGGGGGGG..",
    ],
    &[
        (b'R', 0xD8343E),
        (b'B', 0x3D6FD1),
        (b'Y', 0xFFD257),
        (b'G', 0xD9A22E),
    ],
);
const CLOWN: Look = (
    &[
        "......KKKK......",
        "......KKKK......",
        ".RRR.KKKKKK.RRR.",
        "RRRRRYYYYYYRRRRR",
        "RRDRRRRRRRRRRDRR",
        "RRRRRRDRRDRRRRRR",
        "RRDRRRRRRRRRRDRR",
        ".RRRRDRRRRDRRRR.",
    ],
    &[
        (b'R', 0xF08A24),
        (b'D', 0xC96A14),
        (b'K', 0x3D6FD1),
        (b'Y', 0xFFD257),
    ],
);

// Human Space Flight.
const SATURN: Look = (
    &[
        "......OOOO......",
        ".....OOOOOO...R.",
        "....OOLLOOOORRR.",
        "....OOOOORRRROO.",
        "..RRRRRRROOOO...",
        ".RRR.OOOOOO.....",
        "......OOOO......",
        ".......SS.......",
    ],
    &[
        (b'O', 0xE8A657),
        (b'L', 0xF6CF92),
        (b'R', 0x8E7BD6),
        (b'S', 0xB9C2CE),
    ],
);
const ROCKET: Look = (
    &[
        ".......RR.......",
        "......RRRR......",
        "......WWWW......",
        "......WBBW......",
        "......WBBW......",
        ".....RWWWWR.....",
        "....RRWWWWRR....",
        "....RR.YY.RR....",
    ],
    &[
        (b'R', 0xE5484D),
        (b'W', 0xEEF2F7),
        (b'B', 0x3D8BD8),
        (b'Y', 0xF08A24),
    ],
);
const ANTENNAE: Look = (
    &[
        ".Y..........Y...",
        "YYY........YYY..",
        ".Y..........Y...",
        ".S..........S...",
        "..S........S....",
        "..SS......SS....",
        "..BBBBBBBBBBBB..",
        "..DDDDDDDDDDDD..",
    ],
    &[
        (b'Y', 0xFFD257),
        (b'S', 0xB9C2CE),
        (b'B', 0x5B63C9),
        (b'D', 0x41479B),
    ],
);

// Earth Day.
const TREE: Look = (
    &[
        ".....GGGGGG.....",
        "...GGGLLGGGGG...",
        "..GGGLLGGGGRGG..",
        "..GGRGGGGLLGGG..",
        "..GGGGGRGLLGGG..",
        "...GGGGGGGGGG...",
        ".......TT.......",
        "......TTTT......",
    ],
    &[
        (b'G', 0x4FA65F),
        (b'L', 0x7CC76B),
        (b'R', 0xE5484D),
        (b'T', 0x7A5234),
    ],
);
const SPROUT: Look = (
    &[
        "..GGG......LLL..",
        ".GGGGG....LLLLL.",
        ".GGLGGG..LLLGLL.",
        "..GGLGG..LLGLL..",
        "....GGLGGGLL....",
        ".......GG.......",
        ".......GG.......",
        "......BBBB......",
    ],
    &[(b'G', 0x4FA65F), (b'L', 0x7CC76B), (b'B', 0x7A5234)],
);
const GLOBE: Look = (
    &[
        ".....BBBBBB.....",
        "...BBGGGBBBBB...",
        "..BBGGGGGBBGGB..",
        "..BBBGGGBBGGGB..",
        "..BBBBGBBBGGGB..",
        "..BBBBGGBBBGBB..",
        "...BBBBGBBBBB...",
        ".....BBBBBB.....",
    ],
    &[(b'B', 0x3D8BD8), (b'G', 0x4FA65F)],
);

// Children's Day.
const PARTY: Look = (
    &[
        ".......YY.......",
        "......YYYY......",
        ".......BB.......",
        "......RRRR......",
        "......WWWW......",
        ".....BBBBBB.....",
        ".....RRRRRR.....",
        "....WWWWWWWW....",
    ],
    &[
        (b'Y', 0xFFD257),
        (b'B', 0x3D8BD8),
        (b'W', 0xFFFFFF),
        (b'R', 0xE5484D),
    ],
);
const PROPELLER: Look = (
    &[
        "..RRRRR.YYYYY...",
        ".......SS.......",
        ".......SS.......",
        "....RRYYYYBB....",
        "...RRRYYYYBBB...",
        "..RRRRYYYYBBBB..",
        "..RRRRYYYYBBBB..",
        "..DDDDDDDDDDDDD.",
    ],
    &[
        (b'R', 0xE5484D),
        (b'Y', 0xFFD257),
        (b'B', 0x3D8BD8),
        (b'S', 0xB9C2CE),
        (b'D', 0x2B5F9E),
    ],
);
const PAPER_BOAT: Look = (
    &[
        ".......WW.......",
        "......WWWW......",
        ".....WWWSWW.....",
        "....WWWWSWWW....",
        "WW.WWWWWSWWWW.WW",
        ".WWSSSSSSSSSSWW.",
        "..WWWWWWWWWWWW..",
        "...WWWWWWWWWW...",
    ],
    &[(b'W', 0xFFFFFF), (b'S', 0xBCC8D6)],
);

// Teachers' Day.
const APPLE: Look = (
    &[
        "........T.GG....",
        ".......TGGG.....",
        "....RRRTRRRR....",
        "...RHRRRRRRRR...",
        "...RHRRRRRRRR...",
        "...RRRRRRRRRR...",
        "....RRRRRRRD....",
        ".....RRRRDD.....",
    ],
    &[
        (b'R', 0xD8343E),
        (b'H', 0xFF9AA5),
        (b'D', 0xA82330),
        (b'G', 0x4FA65F),
        (b'T', 0x7A5234),
    ],
);
const GRADUATE: Look = (
    &[
        ".......YY.......",
        "....NNNNNNNN....",
        ".NNNNNNNNNNNNNN.",
        "....NNNNNNNN.Y..",
        "...MMMMMMMMMMY..",
        "...MMMMMMMMMMY..",
        "...MMMMMMMMMYYY.",
        "...MMMMMMMMMYYY.",
    ],
    &[(b'N', 0x34405E), (b'M', 0x26304A), (b'Y', 0xFFD257)],
);
const BOOKS: Look = (
    &[
        "................",
        "...RRRRRRRRRW...",
        "...RRRRRRRRRW...",
        ".WGGGGGGGGGG....",
        ".WGGGGGGGGGG....",
        "..BBBBBBBBBBBW..",
        "..BYYBBBBBBBBW..",
        "..BBBBBBBBBBBW..",
    ],
    &[
        (b'R', 0xD8343E),
        (b'W', 0xFFFFFF),
        (b'G', 0x4FA65F),
        (b'B', 0x3D6FD1),
        (b'Y', 0xFFD257),
    ],
);

// Halloween.
const BAT: Look = (
    &[
        "K..............K",
        "KK...K....K...KK",
        "KKK..KK..KK..KKK",
        "KKKKKKKKKKKKKKKK",
        "KKKKKYKKKKYKKKKK",
        "K.KKKKKKKKKKKK.K",
        "....KKKWWKKK....",
        "......KKKK......",
    ],
    &[(b'K', 0x4A3B63), (b'Y', 0xFFD257), (b'W', 0xFFFFFF)],
);
const WITCH: Look = (
    &[
        ".....VV.........",
        "....VVVV........",
        ".....VVVV.......",
        ".....VVVVVV.....",
        "....VVVVVVVV....",
        "....OOOYYOOO....",
        "...VVVVVVVVVV...",
        "VVVVVVVVVVVVVVVV",
    ],
    &[(b'V', 0x5B3F8C), (b'O', 0xF08A24), (b'Y', 0xFFD257)],
);
const PUMPKIN: Look = (
    &[
        ".......GG.......",
        "......GG........",
        "...OOOOOOOOOO...",
        "..OODOODDOODOO..",
        ".OOODOODDOODOOO.",
        ".OOODOODDOODOOO.",
        ".OOODOODDOODOOO.",
        "..OODOODDOODOO..",
    ],
    &[(b'G', 0x4FA65F), (b'O', 0xF08A24), (b'D', 0xC96A14)],
);
