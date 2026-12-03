pub(crate) const DESCRIPTION: &str = TRANSLATIONS[2].1;
pub(crate) const METADATA: &[u8] = include_bytes!("../metadata.json");

const TRANSLATIONS: &[(&str, &str)] = &[
    ("zh-Hans", "约翰内斯·克雷奇马尔从 2005 年起用数位板画日记，把生活里的尴尬、对技术玩具的着迷和带孩子逛漫画节的见闻画进格子里。翻开早年的单幅，也能读到近年的多页短篇。"),
    ("zh-Hant", "約翰內斯・克雷奇馬爾從 2005 年起用繪圖板畫日記，把生活裡的尷尬、對科技玩具的著迷，以及帶孩子逛漫畫節的見聞畫成一格格故事。從早年的單幅到近年的多頁短篇，都能在裡頭讀到。"),
    ("en", "Johannes Kretzschmar has kept a drawn diary since 2005, finding jokes in awkward moments, a weakness for gadgets and trips to comic festivals with his kid. The archive ranges from early single drawings to recent multipage strips."),
    ("ja", "ヨハネス・クレッチュマーは2005年からペンタブレットで日記を描いてきた。気まずい日常やガジェットへの愛、子どもと出かけた漫画祭の思い出を、初期の一枚絵から近年の数ページの短編まで、ユーモアたっぷりに綴る。"),
    ("ko", "요하네스 크레치마르는 2005년부터 그림 일기를 써 왔다. 일상의 어색한 순간과 기기에 푹 빠진 이야기, 아이와 함께 간 만화 축제까지, 초기의 한 장짜리 그림부터 최근의 여러 쪽짜리 단편에 담았다."),
];
