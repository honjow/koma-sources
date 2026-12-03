pub(crate) const DESCRIPTION: &str = TRANSLATIONS[2].1;
pub(crate) const METADATA: &[u8] = include_bytes!("../metadata.json");

const TRANSLATIONS: &[(&str, &str)] = &[
    ("zh-Hans", "德国漫画家 Johannes Kretzschmar 自 2005 年起更新的德语图文日记漫画《Beetlebum》，题材涵盖个人生活经历、电子设备趣味以及亲子漫展见闻，收录早年单幅与近年多页短篇。"),
    ("zh-Hant", "德國漫畫家 Johannes Kretzschmar 自 2005 年起更新的德語圖文日記漫畫《Beetlebum》，題材涵蓋個人生活經歷、科技產品趣味以及親子漫展見聞，收錄早年單幅與近年多頁短篇。"),
    ("en", "German autobiographical diary webcomic Beetlebum by Johannes Kretzschmar, running since 2005 with strips on everyday awkwardness, tech hobbies, and comic festival trips from early single panels to longer stories."),
    ("ja", "ドイツの漫画家ヨハネス・クレッチュマーが2005年から連載するドイツ語の絵日記ウェブコミック『Beetlebum』。日常の出来事やガジェット趣味、子どもとのイベント参加などを初期の1コマ作品から近年の短編まで収録。"),
    ("ko", "독일 만화가 요하네스 크레치마르가 2005년부터 연재하는 독일어 그림일기 웹코믹 《Beetlebum》. 일상의 에피소드, 전자기기 취미, 자녀와의 만화 축제 경험 등을 초기 단편부터 최근 여러 쪽 단편까지 담았다."),
];
