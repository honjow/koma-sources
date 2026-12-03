pub(crate) const DESCRIPTION: &str = TRANSLATIONS[2].1;
pub(crate) const METADATA: &[u8] = include_bytes!("../metadata.json");

const TRANSLATIONS: &[(&str, &str)] = &[
    ("zh-Hans", "意大利漫画家 Zerocalcare 在个人博客连载的意大利语自嘲随笔漫画合集，聚焦流行文化、生活杂事与社会观察，收录 2011 至 2019 年间的博客连载作品。"),
    ("zh-Hant", "義大利漫畫家 Zerocalcare 在個人部落格連載的義大利語自嘲隨筆漫畫合集，聚焦流行文化、生活雜事與社會觀察，收錄 2011 至 2019 年間的部落格連載作品。"),
    ("en", "Italian autobiographical webcomic archive by cartoonist Zerocalcare, collecting self-deprecating blog strips on pop culture, daily routines, and social commentary published between 2011 and 2019."),
    ("ja", "イタリアの漫画家ゼロカルカーレのブログ漫画アーカイブ。ポップカルチャーや身の回りの出来事、社会観察を自虐的なユーモアで描いた2011〜2019年のイタリア語作品を収録。"),
    ("ko", "이탈리아 만화가 제로칼카레의 블로그 만화 아카이브. 대중문화와 일상 에피소드, 사회 관찰을 자기 풍자적 시선으로 그린 2011~2019년 이탈리아어 연재작을 수록했다."),
];
