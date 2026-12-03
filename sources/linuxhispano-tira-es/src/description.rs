pub(crate) const DESCRIPTION: &str = TRANSLATIONS[2].1;
pub(crate) const METADATA: &[u8] = include_bytes!("../metadata.json");

const TRANSLATIONS: &[(&str, &str)] = &[
    ("zh-Hans", "西班牙作者 Daniel García 创作的技术幽默条漫《Tiras LinuxHispano》，聚焦 Linux、开源硬件与程序员日常，完整归档 2004 年开篇至 2026 年终篇《EOF》共 1,144 则作品。"),
    ("zh-Hant", "西班牙作者 Daniel García 創作的技術幽默條漫《Tiras LinuxHispano》，聚焦 Linux、開源硬體與程式設計師日常，完整歸檔 2004 年開篇至 2026 年終篇《EOF》共 1,144 則作品。"),
    ("en", "Spanish tech humor comic Tiras LinuxHispano by Daniel García focusing on Linux, open-source hardware, and programming life, archiving all 1,144 strips from the 2004 debut through the 2026 finale “EOF”."),
    ("ja", "スペインの作者ダニエル・ガルシアが手掛けたスペイン語のIT系ユーモア漫画『Tiras LinuxHispano』。Linuxやオープンハードウェア、開発者の日常を題材に、2004年の開始から2026年の最終話『EOF』まで全1,144話を収録。"),
    ("ko", "스페인 작가 다니엘 가르시아가 그린 스페인어 IT 유머 만화 《Tiras LinuxHispano》. 리눅스, 오픈 하드웨어, 개발자 일상을 주제로 2004년 첫 화부터 2026년 완결 《EOF》까지 총 1,144편을 아카이브했다."),
];
