pub(crate) const DESCRIPTION: &str = TRANSLATIONS[2].1;
pub(crate) const METADATA: &[u8] = include_bytes!("../metadata.json");

const TRANSLATIONS: &[(&str, &str)] = &[
    ("zh-Hans", "Linux、开源硬件和程序员的日常麻烦，在丹尼尔·加西亚笔下常常几格就有一个包袱。从 2004 年的导读到 2026 年的告别篇《EOF》，共收录 1,144 则。"),
    ("zh-Hant", "Linux、開源硬體和程式設計師的日常麻煩，在丹尼爾・加西亞筆下往往幾格就能抖出一個笑點。從 2004 年的導讀到 2026 年的告別篇《EOF》，共收錄 1,144 則。"),
    ("en", "Daniel García finds punchlines in Linux, open hardware and the everyday frustrations of programming. There are 1,144 strips and entries, from the 2004 introduction to the 2026 farewell, “EOF.”"),
    ("ja", "Linuxやオープンハードウェア、プログラマーのちょっとした苦労を、ダニエル・ガルシアが数コマで笑いに変える。2004年の導入編から2026年の最終話「EOF」まで、全1,144本。"),
    ("ko", "다니엘 가르시아는 리눅스와 오픈 하드웨어, 프로그래머가 일상에서 맞닥뜨리는 골칫거리를 몇 컷 만화로 풀어낸다. 2004년의 소개 편부터 2026년의 마지막 편 〈EOF〉까지 총 1,144편을 담았다."),
];
