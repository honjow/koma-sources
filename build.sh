#!/usr/bin/env bash
# build.sh — Build all sources into .koma packages and generate index.json
# Usage: ./build.sh [--source <name> ...] [--scaffold <name>]
# Requires: cargo (with wasm32-unknown-unknown), zip, jq, koma-source-dev (in PATH or $DEV_RUNNER)
set -euo pipefail

# Prefer rustup toolchain (system cargo may lack wasm32-unknown-unknown target).
# macOS does not provide getent, so fall back to HOME there.
_real_home="${REAL_HOME:-${HOME:-}}"
if [[ -z "$_real_home" ]] && command -v getent >/dev/null 2>&1; then
  _real_home="$(getent passwd "$(id -un)" | cut -d: -f6)"
fi
if [[ -n "$_real_home" && -d "$_real_home/.rustup" && -d "$_real_home/.cargo/bin" ]]; then
  export RUSTUP_HOME="$_real_home/.rustup"
  export CARGO_HOME="$_real_home/.cargo"
  export PATH="$_real_home/.cargo/bin:$PATH"
fi
unset _real_home
if [[ ! -x "${CARGO_HOME:-$HOME/.cargo}/bin/cargo" && -x /opt/homebrew/opt/rustup/bin/cargo ]]; then
  export PATH="/opt/homebrew/opt/rustup/bin:$PATH"
fi

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
SOURCES_DIR="$SCRIPT_DIR/sources"
OUTPUT_DIR="${KOMA_SOURCE_OUTPUT_DIR:-$SCRIPT_DIR/dist}"
RUNNER_FROM_ENV="${DEV_RUNNER:-}"
DEV_RUNNER="${DEV_RUNNER:-$SCRIPT_DIR/target/release/koma-source-dev}"
ICON_VALIDATOR="$SCRIPT_DIR/scripts/validate-source-icon.py"
RELEASE_ICON_DIR="$OUTPUT_DIR/release-icons"
RELEASE_PACKAGE_DIR="$OUTPUT_DIR/release-packages"

# Source registry: source name | crate directory | nsfw | minimum Koma version.
# Keep this Bash 3 compatible for macOS /bin/bash.
SOURCE_ENTRIES='
globalcomix-tr|globalcomix-tr|true|1.5.5
globalcomix-nl|globalcomix-nl|true|1.5.5
globalcomix-th|globalcomix-th|true|1.5.5
globalcomix-ar|globalcomix-ar|true|1.5.5
globalcomix-pl|globalcomix-pl|true|1.5.5
globalcomix-vi|globalcomix-vi|true|1.5.5
globalcomix-ru|globalcomix-ru|true|1.5.5
globalcomix-de|globalcomix-de|true|1.5.5
globalcomix-id|globalcomix-id|true|1.5.5
globalcomix-es|globalcomix-es|true|1.5.5
globalcomix-it|globalcomix-it|true|1.5.5
globalcomix-pt|globalcomix-pt|true|1.5.5
namicomi-ru|namicomi-ru|false|1.5.5
namicomi-id|namicomi-id|false|1.5.5
namicomi-ar|namicomi-ar|false|1.5.5
mangatimesquare-ja|mangatimesquare-ja|false|1.5.5
namicomi-pl|namicomi-pl|false|1.5.5
namicomi-ko|namicomi-ko|false|1.5.5
comicseasons-ja|comicseasons-ja|false|1.5.5
comicyours-ja|comicyours-ja|false|1.5.5
comicborder-ja|comicborder-ja|false|1.5.5
comicogyaaa-ja|comicogyaaa-ja|false|1.5.5
feelweb-ja|feelweb-ja|false|1.5.5
ourfeel-ja|ourfeel-ja|false|1.5.5
namicomi-fr|namicomi-fr|false|1.5.5
namicomi-ja|namicomi-ja|false|1.5.5
namicomi-de|namicomi-de|false|1.5.5
webtoons-id|webtoons-id|false|1.5.5
webtoons-th|webtoons-th|false|1.5.5
namicomi-it|namicomi-it|false|1.5.5
webtoons-fr|webtoons-fr|false|1.5.5
webtoons-de|webtoons-de|false|1.5.5
namicomi-pt-br|namicomi-pt-br|false|1.5.5
comicgardo-ja|comicgardo-ja|false|1.5.5
comiczenon-ja|comiczenon-ja|false|1.5.5
ichicomi-ja|ichicomi-ja|false|1.5.5
globalcomix-fr|globalcomix-fr|true|1.5.5
namicomi-es|namicomi-es|false|1.5.5
webtoons-es|webtoons-es|false|1.5.5
comicearthstar-ja|comicearthstar-ja|false|1.5.5
magcomi-ja|magcomi-ja|false|1.5.5
comictrail-ja|comictrail-ja|false|1.5.5
meitulu|meitulu|true|1.5.5
cosplaytele|cosplaytele|true|0.1.4
buondua|buondua|true|1.4.1
sundaywebevery-ja|sundaywebevery-ja|false|1.5.5
ganganonline-ja|ganganonline-ja|false|0.1.0
kadocomi-ja|kadocomi-ja|false|1.5.5
everiaclub|everiaclub|true|0.1.0
misskon|misskon|true|0.1.0
foamgirl|foamgirl|true|0.1.0
jjcos|jjcos|true|1.5.5
nicovideoseiga-ja|nicovideoseiga-ja|false|1.5.5
mangataro-en|mangataro-en|false|1.5.5
junmeitu|junmeitu|true|1.5.5
mangapill-en|mangapill-en|false|1.5.5
kuragebunch-ja|kuragebunch-ja|false|1.5.5
comicaction-ja|comicaction-ja|false|1.5.5
magazinepocket-ja|magazinepocket-ja|false|1.5.5
fourkhd|fourkhd|true|0.1.0
idolgravureprincessdate|idolgravureprincessdate|true|0.1.0
xiutaku|xiutaku|true|1.4.1
kiutaku|kiutaku|true|1.2.0
hentaifox-zh|hentaifox-zh|true|0.1.1
3hentai-zh|3hentai-zh|true|0.1.1
nnhanman-zh|nnhanman-zh|true|0.1.1
mangaxiaosi-zh|mangaxiaosi-zh|true|1.4.1
huanta-zh|huanta-zh|false|0.1.1
xcomic-zh|xcomic-zh|true|0.1.4
asmhentai-zh|asmhentai-zh|true|0.1.1
mh160|mh160|false|1.4.1
nhentaixxx-zh|nhentaixxx-zh|true|0.1.1
nhentaito-zh|nhentaito-zh|true|0.1.1
hcomic-zh|hcomic-zh|true|0.1.1
miaoqu|miaoqu|false|0.1.1
ikmmh-zh|ikmmh-zh|true|0.1.1
hentaihand-zh|hentaihand-zh|true|0.1.1
laya-zh-hant|laya-zh-hant|false|0.1.1
people2-marked-zh-hant|people2-marked-zh-hant|false|0.1.1
fjumonkey-zh-hant|fjumonkey-zh-hant|false|0.1.1
immark-zh-hant|immark-zh-hant|false|0.1.1
mixflavor-life-zh-hant|mixflavor-life-zh-hant|false|0.1.1
mycomic|mycomic|true|1.4.2
rumanhua|rumanhua|false|1.4.1
ikanmh|ikanmh|true|1.4.1
bikamanhua|bikamanhua|false|1.4.1
yiqiqimanhua|yiqiqimanhua|true|1.4.1
manhuamanga|manhuamanga|true|1.4.1
bakamh|bakamh|true|1.6.1
miwumh|miwumh|true|1.6.1
mitaku|mitaku|true|1.5.5
metarthunter|metarthunter|true|1.5.5
femjoyhunter|femjoyhunter|true|1.5.5
playmatehunter|playmatehunter|true|1.5.5
xarthunter|xarthunter|true|1.5.5
elitebabes|elitebabes|true|1.5.5
ftvhunter|ftvhunter|true|1.5.5
joymiihub|joymiihub|true|1.5.5
nakedpics|nakedpics|true|1.5.5
comicskingdom|comicskingdom|false|1.5.5
novelcool|novelcool|false|1.5.5
olympusscanlation|olympusscanlation|false|1.5.5
flamecomics|flamecomics|false|1.5.5
theduckwebcomics|theduckwebcomics|false|1.5.5
yawaspi-ja|yawaspi-ja|false|1.5.5
hivetoons|hivetoons|false|1.5.5
mangabox-ja|mangabox-ja|false|1.5.5
mangareadorg|mangareadorg|false|1.5.5
ganma-ja|ganma-ja|false|1.5.5
voyceme|voyceme|false|1.5.5
webcomics-en|webcomics-en|false|1.5.5
mangameets-ja|mangameets-ja|false|1.5.5
webkomph|webkomph|false|1.5.5
daysneo-ja|daysneo-ja|false|1.5.5
jumprookie-ja|jumprookie-ja|false|1.5.5
namicomi-bg|namicomi-bg|false|1.5.5
mangashinchan-ja|mangashinchan-ja|false|1.5.5
comicessay-ja|comicessay-ja|false|1.5.5
namicomi-hu|namicomi-hu|false|1.5.5
comicnettai-ja|comicnettai-ja|false|1.5.5
comicpolaris-ja|comicpolaris-ja|false|1.5.5
namicomi-es-419|namicomi-es-419|false|1.5.5
zerosumonline-ja|zerosumonline-ja|false|1.5.5
swordscomic-en|swordscomic-en|false|1.5.5
dbmultiverse-en|dbmultiverse-en|false|1.5.5
saizensen-ja|saizensen-ja|false|1.5.5
schlockmercenary-en|schlockmercenary-en|false|1.5.5
foxtrot-en|foxtrot-en|false|1.5.5
namesake-en|namesake-en|false|1.5.5
poorlydrawnlines-en|poorlydrawnlines-en|false|1.5.5
buttersafe-en|buttersafe-en|false|1.5.5
riceboy-en|riceboy-en|false|1.5.5
badmachinery-en|badmachinery-en|false|1.5.5
savagechickens-en|savagechickens-en|false|1.5.5
litterboxcomics-en|litterboxcomics-en|false|1.5.5
monkeyuser-en|monkeyuser-en|false|1.5.5
docrat-en|docrat-en|false|1.5.5
gunnerkrigg-en|gunnerkrigg-en|false|1.5.5
sleeplessdomain-en|sleeplessdomain-en|false|1.5.5
turnoff-en|turnoff-en|false|1.5.5
loadingartist-en|loadingartist-en|false|1.5.5
birdandmoon-en|birdandmoon-en|false|1.5.5
cucumberquest-en|cucumberquest-en|false|1.5.5
exocomics-en|exocomics-en|false|1.5.5
kiwiblitz-en|kiwiblitz-en|false|1.5.5
phdcomics-en|phdcomics-en|false|1.5.5
harpygee-en|harpygee-en|false|1.5.5
diggercomic-en|diggercomic-en|false|1.5.5
zenpencils-en|zenpencils-en|false|1.5.5
wormworldsaga-en|wormworldsaga-en|false|1.5.5
teadragonsociety-en|teadragonsociety-en|false|1.5.5
atomicrobo-en|atomicrobo-en|false|1.5.5
copper-en|copper-en|false|1.5.5
scurry-en|scurry-en|false|1.5.5
superherogirl-en|superherogirl-en|false|1.5.5
ozyandmillie-en|ozyandmillie-en|false|1.5.5
monsterpulse-en|monsterpulse-en|false|1.5.5
checkplease-en|checkplease-en|false|1.5.5
thepropertyofhate-en|thepropertyofhate-en|false|1.5.5
journeyupstream-en|journeyupstream-en|false|1.5.5
standstillstaysilent-en|standstillstaysilent-en|false|1.5.5
lackadaisy-en|lackadaisy-en|false|1.5.5
sakana-en|sakana-en|false|1.5.5
blindsprings-en|blindsprings-en|false|1.5.5
daughterofthelilies-en|daughterofthelilies-en|false|1.5.5
strays-en|strays-en|false|1.5.5
thegamercat-en|thegamercat-en|false|1.5.5
witchy-en|witchy-en|false|1.5.5
housepets-en|housepets-en|false|1.5.5
howtobeawerewolf-en|howtobeawerewolf-en|false|1.5.5
fantuanmanhua-zh-hant|fantuanmanhua-zh-hant|false|1.5.5
propsops-th|propsops-th|false|1.5.5
comocosplay-ja|comocosplay-ja|false|1.5.5
metamanga-zh-hant|metamanga-zh-hant|false|1.5.5
acosta-ja|acosta-ja|false|1.5.5
cosplaymode-ja|cosplaymode-ja|false|1.5.5
acgnip-zh-hant|acgnip-zh-hant|false|1.5.5
zerostudio-zh-hant|zerostudio-zh-hant|false|1.5.5
nozlan-en|nozlan-en|false|1.5.5
tatamicomic-zh|tatamicomic-zh|false|1.5.5
chinacos-ja|chinacos-ja|false|1.5.5
manylemons-en|manylemons-en|false|1.5.5
tntb-comics-zh-hant|tntb-comics-zh-hant|false|1.5.5
worldcosplaysummit-ja|worldcosplaysummit-ja|false|1.5.5
dragonconphotos-en|dragonconphotos-en|false|1.5.5
familycouncil-zh-hant|familycouncil-zh-hant|false|1.5.5
cospix-en|cospix-en|false|1.5.5
g33khq-cosplay-en|g33khq-cosplay-en|false|1.5.5
ipteencomic-zh-hans|ipteencomic-zh-hans|false|1.5.5
plusultraphotos-en|plusultraphotos-en|false|1.5.5
upcomingconsphotos-en|upcomingconsphotos-en|false|1.5.5
hrcmcomics-zh-hant|hrcmcomics-zh-hant|false|1.5.5
cypruscomiccon-en|cypruscomiccon-en|false|1.5.5
skvcosplay-de|skvcosplay-de|false|1.5.5
skywingknights-en|skywingknights-en|false|1.5.5
smojcosplay-en|smojcosplay-en|false|1.5.5
woodenkatphoto-en|woodenkatphoto-en|false|1.5.5
gnncosplay-zh-hant|gnncosplay-zh-hant|false|1.5.5
ghostgirlproductions-en|ghostgirlproductions-en|false|1.5.5
socalcosplayphotog-en|socalcosplayphotog-en|false|1.5.5
nlpistorybook-zh-hant|nlpistorybook-zh-hant|false|1.5.5
cosplayphoto-fr|cosplayphoto-fr|false|1.5.5
blackowlstudio-fr|blackowlstudio-fr|false|1.5.5
gamerskycosplay-zh-hans|gamerskycosplay-zh-hans|false|1.5.5
pixelatedimages-en|pixelatedimages-en|false|1.5.5
animecinemaclub-en|animecinemaclub-en|false|1.5.5
17173cosplay-zh-hans|17173cosplay-zh-hans|false|1.5.5
fetistov-en|fetistov-en|false|1.5.5
shunkan-en|shunkan-en|false|1.5.5
manhuacube-zh-hans|manhuacube-zh-hans|false|1.5.5
4gamerscosplay-zh-hant|4gamerscosplay-zh-hant|true|1.5.5
nijiophotography-en|nijiophotography-en|false|1.5.5
sheziscience-zh-hant|sheziscience-zh-hant|false|1.5.5
akitoscosplay-zh-hant|akitoscosplay-zh-hant|false|1.5.5
jeffjenkinsphoto-en|jeffjenkinsphoto-en|false|1.5.5
adamscottphoto-en|adamscottphoto-en|false|1.5.5
thevariant-en|thevariant-en|false|1.5.5
fandomspotlite-en|fandomspotlite-en|false|1.5.5
abukuma-zh-hant|abukuma-zh-hant|false|1.5.5
aruepc-zh-hant|aruepc-zh-hant|true|1.5.5
spookyelectric-en|spookyelectric-en|false|1.5.5
aimanga-zh-hans|aimanga-zh-hans|false|1.5.5
martinwongphoto-en|martinwongphoto-en|false|1.5.5
ichigokitty-en|ichigokitty-en|false|1.5.5
torchcomics-ja|torchcomics-ja|false|1.5.5
animatetimescosplay-ja|animatetimescosplay-ja|false|1.5.5
comicmeteor-ja|comicmeteor-ja|false|1.5.5
mangano-ja|mangano-ja|false|1.5.5
baobua|baobua|true|1.5.5
insidegamescosplay-ja|insidegamescosplay-ja|false|1.5.5
smacmag|smacmag|false|1.5.5
animeanimecosplay-ja|animeanimecosplay-ja|false|1.5.5
wpbgravure-ja|wpbgravure-ja|true|1.5.5
girlsnews-ja|girlsnews-ja|false|1.5.5
entamenext-ja|entamenext-ja|false|1.5.5
wwschannel-ja|wwschannel-ja|false|1.5.5
comicporta-ja|comicporta-ja|false|1.5.5
animefreakscosplay-ja|animefreakscosplay-ja|false|1.5.5
dengekicosplay-ja|dengekicosplay-ja|false|1.5.5
eighteenmanhua|eighteenmanhua|true|1.6.1
creativecomic|creativecomic|false|1.5.5
kanman|kanman|false|1.4.1
tibiucomics|tibiucomics|true|1.4.1
bookwalkertw|bookwalkertw|false|1.5.6
toptoon|toptoon|false|1.4.1
vomic|vomic|false|1.4.1
boylove|boylove|true|1.5.5
hikarinagi|hikarinagi|false|1.6.0
roumanwu|roumanwu|true|1.5.5
jcomic|jcomic|true|1.4.1
manwa|manwa|true|1.5.5
rumanhuaunoriginal|rumanhuaunoriginal|false|1.4.1
dumanwu|dumanwu|false|1.4.1
hanime1|hanime1|true|1.4.1
relamanhua|relamanhua|true|1.4.1
manben|manben|false|1.4.1
mikagogo|mikagogo|true|1.4.1
digimonweb-zh|digimonweb-zh|false|1.4.1
jiulingmanhua|jiulingmanhua|true|1.4.1
xsnvshen|xsnvshen|true|1.4.1
jisumanhua|jisumanhua|true|1.4.1
dogemanga|dogemanga|true|1.4.1
xipimanhua|xipimanhua|true|1.4.1
budingmanhua|budingmanhua|true|1.4.1
woaimanhua|woaimanhua|false|1.4.1
longjm|longjm|true|1.4.2
tongli|tongli|false|0.1.1
oldmasterq-zh-hant|oldmasterq-zh-hant|false|0.1.1
namepara-zh-hant|namepara-zh-hant|false|0.1.1
cmanhua|cmanhua|true|0.1.0
mangadex-zh-hant|mangadex-zh-hant|true|0.1.0
mangadex-zh-hans|mangadex-zh-hans|true|0.1.0
tipo-ipmini-zh-hant|tipo-ipmini-zh-hant|false|0.1.1
webtoons-zh-hant|webtoons_zh_hant|false|0.1.0
simplyhentai-zh|simplyhentai-zh|true|1.4.1
cartoon18-zh|cartoon18-zh|true|0.1.0
hko-weather-family-zh-hant|hko-weather-family-zh-hant|false|0.1.1
scitechvista-zh-hant|scitechvista-zh-hant|false|0.1.1
protectors-zh|protectors-zh|false|0.1.1
namicomi-zh-hans|namicomi-zh-hans|false|0.1.0
namicomi-zh-hant|namicomi-zh-hant|false|0.1.0
soc-zh|soc-zh|false|0.1.1
guazimanhua|guazimanhua|false|0.1.0
pixiv-zh|pixiv-zh|true|0.1.0
mangaball-zh|mangaball-zh|true|0.1.0
xcomic-zh-hant|xcomic-zh-hant|true|0.1.4
bluearchive-zh|bluearchive-zh|false|0.1.1
dota2-zh|dota2-zh|false|0.1.1
majsoul-zh|majsoul-zh|false|0.1.1
onmyoji-zh|onmyoji-zh|false|0.1.1
sixmh|sixmh|true|0.1.0
globalcomix-zh-hans|globalcomix-zh-hans|true|0.1.0
goda|goda|false|1.4.1
comicfury-zh|comicfury-zh|true|0.1.0
xkcd-zh|xkcd-zh|false|0.1.0
weicomic-ronshaonien|weicomic-ronshaonien|false|1.4.0
dbmultiverse-zh|dbmultiverse-zh|false|0.1.0
bns-zh-hant|bns-zh-hant|false|0.1.1
genshin-zh|genshin-zh|false|0.1.0
fgo-zh|fgo-zh|false|0.1.1
magireco-zh|magireco-zh|false|0.1.1
baozimh|baozimh|false|1.4.2
mangadex|mangadex|true|0.1.0
mangabz|mangabz|false|1.4.1
manhuaren|manhuaren|false|1.4.1
manhuadui|manhuadui|true|1.6.1
zaimanhua|zaimanhua|false|0.1.0
happymh|happymh|false|0.1.0
manhuagui|manhuagui|true|1.4.1
terrahistoricus|terrahistoricus|false|0.1.0
noyacg|noyacg|true|0.1.0
komiic|komiic|true|1.3.0
dm5|dm5|true|0.1.0
comicabc|comicabc|false|0.1.0
zerobyw|zerobyw|true|0.1.0
manhuashe|manhuashe|true|1.4.1
dongmanmanhua|dongmanmanhua|false|0.1.0
manhuawu|manhuawu|false|1.4.2
manwamanhua|manwamanhua|true|1.5.5
favcomic|favcomic|true|1.5.5
hanabimanga|hanabimanga|true|1.5.5
iqiyi|iqiyi|false|0.1.4
jiuermanhua|jiuermanhua|true|0.1.0
zazhimi|zazhimi|false|0.1.0
mh1234|mh1234|false|1.4.1
hanman18|hanman18|true|0.1.0
example-demo|example-demo|false|0.1.0
tencentcomics|tencentcomics|false|0.1.0
bh3|bh3|false|0.1.0
kuaikan|kuaikan|false|0.1.0
webtoons|webtoons|false|0.1.0
lol-zh|lol-zh|false|0.1.1
honorofkings-zh|honorofkings-zh|false|0.1.1
pgr-zh|pgr-zh|false|0.1.1
picacomic|picacomic|true|1.6.1
copymanga|copymanga|true|1.4.1
wnacg|wnacg|true|1.4.1
hentaiclub|hentaiclub|true|1.4.1
bilimanga|bilimanga|true|1.4.1
jinmantiantang|jinmantiantang|true|1.4.3
utifa|utifa|true|1.2.0
acgn|acgn|false|1.4.0
tapastic|tapastic|true|1.2.0
mangapluscreators-en|mangapluscreators-en|false|0.1.1
navercomic-ko|navercomic-ko|false|1.4.1
twi4-ja|twi4-ja|false|1.4.1
peppercarrot|peppercarrot|false|1.4.1
globalcomix-en|globalcomix-en|true|0.1.0
namicomi-en|namicomi-en|false|0.1.0
xkcd-en|xkcd-en|false|0.1.0
comicfury-en|comicfury-en|true|0.1.0
comicfury-es|comicfury-es|true|1.5.5
comicfury-fr|comicfury-fr|true|1.5.5
comicfury-ja|comicfury-ja|true|1.5.5
comicfury-pt-br|comicfury-pt-br|true|1.5.5
comicfury-de|comicfury-de|true|1.5.5
comicfury-it|comicfury-it|true|1.5.5
comicfury-pl|comicfury-pl|true|1.5.5
comicfury-ru|comicfury-ru|true|1.5.5
comicfury-fi|comicfury-fi|true|1.5.5
comicfury-other|comicfury-other|true|1.5.5
comicfury-notext|comicfury-notext|true|1.5.5
comicfury-all|comicfury-all|true|1.5.5
smbc-en|smbc-en|false|0.1.0
questionablecontent-en|questionablecontent-en|false|0.1.0
commitstrip-en|commitstrip-en|false|0.1.0
leercapitulo-es|leercapitulo-es|false|1.5.5
aralosbd-fr|aralosbd-fr|false|1.5.5
acomics-ru|acomics-ru|true|0.1.0
weebcentral-en|weebcentral-en|true|0.1.0
shonenjumpplus-ja|shonenjumpplus-ja|false|1.5.5
tonarinoyoungjump-ja|tonarinoyoungjump-ja|false|1.5.5
comicdays-ja|comicdays-ja|false|1.5.5
dynasty-en|dynasty-en|true|0.1.0
internetarchive|internetarchive|false|0.1.0
chafumi-ja|chafumi-ja|false|1.5.5
dennomavo-ja|dennomavo-ja|false|1.5.5
nikkangecchan-ja|nikkangecchan-ja|false|1.5.5
historyofhyrule-ja|historyofhyrule-ja|false|1.5.5
starimpact-en|starimpact-en|false|1.5.5
forgottenorder-en|forgottenorder-en|false|1.5.5
mangadraft-fr|mangadraft-fr|false|1.5.5
awkwardzombie-en|awkwardzombie-en|false|1.5.5
mangaz-ja|mangaz-ja|false|1.5.5
nichtlustig-de|nichtlustig-de|false|1.5.5
girlgenius-en|girlgenius-en|false|1.5.5
maliki-fr|maliki-fr|false|1.5.5
coronaex-ja|coronaex-ja|false|1.5.5
dragonmail-es|dragonmail-es|false|1.5.5
drive-en|drive-en|false|1.5.5
orderofthestick-en|orderofthestick-en|false|1.5.5
elgoonishshive-en|elgoonishshive-en|false|1.5.5
theglassscientists-en|theglassscientists-en|false|1.5.5
gcomics-es|gcomics-es|false|1.5.5
bouletcorp-fr|bouletcorp-fr|false|1.5.5
dinosaurcomics-en|dinosaurcomics-en|false|1.5.5
dashasenhaus-es|dashasenhaus-es|false|1.5.5
sarahburrini-de|sarahburrini-de|false|1.5.5
freefall-en|freefall-en|false|1.5.5
bloglaurel-fr|bloglaurel-fr|false|1.5.5
willtirando-pt-br|willtirando-pt-br|false|1.5.5
bichinhosdejardim-pt-br|bichinhosdejardim-pt-br|false|1.5.5
tamberlane-en|tamberlane-en|false|1.5.5
wondermark-en|wondermark-en|false|1.5.5
skindeep-en|skindeep-en|false|1.5.5
sofiaeotto-pt-br|sofiaeotto-pt-br|false|1.5.5
hatopop-ja|hatopop-ja|false|1.5.5
breakingcatnews-en|breakingcatnews-en|false|1.5.5
humorme-fr|humorme-fr|false|1.5.5
mamekichimameko-ja|mamekichimameko-ja|false|1.5.5
umsabadoqualquer-pt-br|umsabadoqualquer-pt-br|false|1.5.5
zerocalcare-it|zerocalcare-it|false|1.5.5
linuxhispano-tira-es|linuxhispano-tira-es|false|1.5.5
beetlebum-de|beetlebum-de|false|1.5.5
citytoon-fr|citytoon-fr|false|1.5.5
islieb-de|islieb-de|false|1.5.5
elsistemad13-es|elsistemad13-es|false|1.5.5
grisebouille-fr-en|grisebouille-fr-en|false|1.5.5
mentirinhas-pt-br|mentirinhas-pt-br|false|1.5.5
amphibian-en|amphibian-en|false|1.5.5
'

SOURCE_APP_VERSION_RE='^(0|[1-9][0-9]{0,8})\.(0|[1-9][0-9]{0,8})\.(0|[1-9][0-9]{0,8})$'

source_names() {
  while IFS='|' read -r name _dir _nsfw _min_app_version; do
    [[ -n "$name" ]] && printf '%s\n' "$name"
  done <<< "$SOURCE_ENTRIES"
}

source_crate_dir() {
  local target="$1"
  while IFS='|' read -r name dir _nsfw _min_app_version; do
    if [[ "$name" == "$target" ]]; then
      printf '%s\n' "$dir"
      return 0
    fi
  done <<< "$SOURCE_ENTRIES"
}

source_nsfw() {
  local target="$1"
  while IFS='|' read -r name _dir nsfw _min_app_version; do
    if [[ "$name" == "$target" ]]; then
      printf '%s\n' "$nsfw"
      return 0
    fi
  done <<< "$SOURCE_ENTRIES"
}

source_min_app_version() {
  local target="$1"
  while IFS='|' read -r name _dir _nsfw min_app_version; do
    if [[ "$name" == "$target" ]]; then
      printf '%s\n' "$min_app_version"
      return 0
    fi
  done <<< "$SOURCE_ENTRIES"
}

selected_source_names() {
  if [[ ${#ONLY_SOURCES[@]} -gt 0 ]]; then
    printf '%s\n' "${ONLY_SOURCES[@]}" | awk '!seen[$0]++'
  else
    for name in $(source_names); do
      [[ "$name" == "example-demo" ]] && continue
      printf '%s\n' "$name"
    done
  fi
}

# Compile the teaching demo as well; only production sources are distributed.
compiled_source_names() {
  if [[ ${#ONLY_SOURCES[@]} -gt 0 ]]; then
    selected_source_names
  else
    source_names
  fi
}

REPO_URL="${KOMA_REPO_URL:-https://github.com/honjow/koma-sources}"

ONLY_SOURCES=()
VERSION_TAG=""
CHECK_REGISTRY=0
COMPILE_ONLY=0
PACKAGE_ONLY=0
SCAFFOLD_NAME=""
while [[ $# -gt 0 ]]; do
  case "$1" in
    --compile-only) COMPILE_ONLY=1; shift ;;
    --package-only) PACKAGE_ONLY=1; shift ;;
    --check-registry) CHECK_REGISTRY=1; shift ;;
    --source) ONLY_SOURCES+=("$2"); shift 2 ;;
    --tag) VERSION_TAG="$2"; shift 2 ;;
    --scaffold) SCAFFOLD_NAME="$2"; shift 2 ;;
    *) echo "Unknown option: $1" >&2; exit 2 ;;
  esac
done

log() { echo "$@" >&2; }

validate_selected_source_icons() {
  local name crate_dir
  if ! command -v python3 >/dev/null 2>&1; then
    log "ERROR: python3 and Pillow are required to validate source icons"
    return 1
  fi
  for name in $(selected_source_names); do
    crate_dir="$(source_crate_dir "$name")"
    python3 "$ICON_VALIDATOR" --source-dir "$SOURCES_DIR/$crate_dir" >&2
  done
}

validate_selected_source_registry() {
  local name min_app_version
  for name in $(selected_source_names); do
    min_app_version="$(source_min_app_version "$name")"
    if [[ ! "$min_app_version" =~ $SOURCE_APP_VERSION_RE ]]; then
      log "ERROR: source $name has invalid minimum Koma version: $min_app_version"
      return 1
    fi
  done
}

if [[ -n "$SCAFFOLD_NAME" ]]; then
  "$SCRIPT_DIR/scripts/scaffold-source.sh" "$SCAFFOLD_NAME"
  exit 0
fi

# Check the declared registry against Cargo workspace members before any build.
# Python 3.11+ is provided by CI; no provider network calls are made here.
REGISTRY_ENTRIES="$SOURCE_ENTRIES" python3 - "$SCRIPT_DIR" <<'PYREG'
import os, sys, tomllib
from pathlib import Path
root = Path(sys.argv[1])
rows = [r.split('|') for r in os.environ['REGISTRY_ENTRIES'].splitlines() if r]
if any(len(r) != 4 for r in rows):
    raise SystemExit('Invalid source registry row')
workspace = {m for m in tomllib.loads((root/'Cargo.toml').read_text())['workspace']['members'] if m.startswith('sources/')}
registered = ['sources/' + r[1] for r in rows]
if len(set(registered)) != len(registered) or len({r[0] for r in rows}) != len(rows):
    raise SystemExit('Duplicate source registry identity/directory')
if workspace != set(registered):
    raise SystemExit('Registry coverage mismatch: missing=' + repr(sorted(workspace-set(registered))) + ' extra=' + repr(sorted(set(registered)-workspace)))
if any(r[2] not in ('true','false') for r in rows):
    raise SystemExit('Invalid source nsfw flag')
print(f'Registry covers {len(workspace)-1} production sources and one teaching demo', file=sys.stderr)
PYREG
if [[ ${#ONLY_SOURCES[@]} -eq 0 ]]; then
  python3 "$SCRIPT_DIR/scripts/check_copy_style.py"
fi
if [[ "$CHECK_REGISTRY" == 1 ]]; then
  exit 0
fi
if [[ ${#ONLY_SOURCES[@]} -gt 0 ]]; then
  for name in "${ONLY_SOURCES[@]}"; do
    if [[ -z "$(source_crate_dir "$name")" ]]; then
      log "ERROR: unknown source: $name"; exit 1
    fi
  done
fi

log "▸ Validating source registry..."
validate_selected_source_registry


build_source() {
  local name="$1"
  local crate_dir
  crate_dir="$(source_crate_dir "$name")"
  local src_path="$SOURCES_DIR/$crate_dir"
  
  if [[ ! -d "$src_path" ]]; then
    log "ERROR: source directory not found: $src_path"
    return 1
  fi

  log "▸ Packaging $name..."
  
  # Find the wasm file (workspace builds output to root target/)
  local crate_name
  crate_name=$(grep '^name' "$src_path/Cargo.toml" | head -1 | sed 's/.*= *"\(.*\)"/\1/')
  local wasm_file="${CARGO_TARGET_DIR:-$SCRIPT_DIR/target}/wasm32-unknown-unknown/release/${crate_name}.wasm"
  if [[ ! -f "$wasm_file" ]]; then
    # fallback: try crate-local target
    wasm_file="$src_path/target/wasm32-unknown-unknown/release/${crate_name}.wasm"
  fi
  if [[ ! -f "$wasm_file" ]]; then
    log "ERROR: no wasm output found for $name (expected $wasm_file)"
    return 1
  fi

  local wasm_limit
  wasm_limit="$(jq -er '.wasmBuild.maxBytes // 0 | select(type == "number" and . >= 0 and floor == .)' "$src_path/metadata.json")"
  if [[ "$wasm_limit" -gt 0 && "$(wc -c < "$wasm_file")" -gt "$wasm_limit" ]]; then
    log "ERROR: $name WASM exceeds its declared size limit"; return 1
  fi

  # Extract source info via dev runner
  local info
  if ! info=$("$DEV_RUNNER" info "$wasm_file" 2>/dev/null); then
    log "ERROR: source metadata extraction failed for $name"
    return 1
  fi
  
  local src_id src_name src_version src_lang src_author src_desc src_content_rating
  src_id=$(echo "$info" | jq -r '.data.sourceInfo.id')
  src_name=$(echo "$info" | jq -r '.data.sourceInfo.name')
  src_version=$(echo "$info" | jq -r '.data.sourceInfo.version')
  src_lang=$(echo "$info" | jq -r '.data.sourceInfo.language')
  src_author=$(echo "$info" | jq -r '.data.sourceInfo.author')
  src_desc=$(echo "$info" | jq -r '.data.sourceInfo.description | if . == null then "" else . end')
  src_content_rating=$(echo "$info" | jq -r '.data.sourceInfo.contentRating')
  
  local nsfw min_app_version
  nsfw="$(source_nsfw "$name")"
  nsfw="${nsfw:-false}"
  min_app_version="$(source_min_app_version "$name")"
  
  local source_metadata
  if [[ "$name" == "example-demo" ]]; then
    source_metadata="$(python3 "$SCRIPT_DIR/scripts/read-source-localized-metadata.py" "$src_path/metadata.json")" || return 1
  else
    source_metadata="$(python3 "$SCRIPT_DIR/scripts/read-source-localized-metadata.py" "$src_path/metadata.json" --require-homepage)" || return 1
  fi

  local icon_name
  icon_name="$(python3 "$ICON_VALIDATOR" --source-dir "$src_path" --print-name)"

  # Optional package declaration; the App still requires per-source user consent.
  local web_session_origins='[]'
  if [[ -f "$src_path/web-session-origins.json" ]]; then
    web_session_origins="$(jq -ce 'if type == "array" and all(.[]; type == "string" and test("^https://[A-Za-z0-9.-]+(:[0-9]+)?$")) then . else error("invalid web session origins") end' "$src_path/web-session-origins.json")"
  fi

  local pkg_dir="$OUTPUT_DIR/pkg/$name"
  mkdir -p "$pkg_dir"

  local processor_crate="" wasm_hash=""
  if [[ -f "$src_path/metadata.json" ]]; then
    processor_crate="$(jq -r '.wasmBuild.imageProcessorCrate // ""' "$src_path/metadata.json")" || return 1
  fi
  if jq -e '.requiredImageDecodes | arrays | index("wasm_image_v1") != null' <<< "$source_metadata" >/dev/null; then
    if [[ ! "$processor_crate" =~ ^[a-zA-Z0-9][a-zA-Z0-9_-]*$ ]] || [[ -z "$min_app_version" ]]; then
      log "ERROR: $name requires wasmBuild.imageProcessorCrate and minAppVersion"; return 1
    fi
    CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS="${CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS:+$CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS }-C target-feature=-reference-types -C link-arg=--strip-all -C link-arg=--max-memory=8388608" \
      cargo build --locked --release --target wasm32-unknown-unknown -p "$processor_crate" >&2 || return 1
    local processor_wasm="${CARGO_TARGET_DIR:-$SCRIPT_DIR/target}/wasm32-unknown-unknown/release/${processor_crate//-/_}.wasm"
    wasm_hash="$(python3 "$SCRIPT_DIR/scripts/bundle-source-image-processor.py" "$wasm_file" "$processor_wasm" "$pkg_dir/source.wasm")" || return 1
    source_metadata="$(jq -c --arg hash "$wasm_hash" '. + {wasmSha256: $hash}' <<< "$source_metadata")" || return 1
    if [[ "$wasm_limit" -gt 0 && "$(wc -c < "$pkg_dir/source.wasm")" -gt "$wasm_limit" ]]; then
      log "ERROR: $name bundled WASM exceeds its declared size limit"; return 1
    fi
  elif [[ -n "$processor_crate" ]]; then
    log "ERROR: $name declares an image processor crate without wasm_image_v1"; return 1
  else
    cp "$wasm_file" "$pkg_dir/source.wasm"
  fi

  # Create manifest.json
  
  jq -n \
    --arg id "$src_id" \
    --arg name "$src_name" \
    --arg version "$src_version" \
    --arg lang "$src_lang" \
    --argjson nsfw "$nsfw" \
    --arg author "$src_author" \
    --arg description "$src_desc" \
    --arg contentRating "$src_content_rating" \
    --arg minAppVersion "$min_app_version" \
    --arg icon "$icon_name" \
    --argjson sourceMetadata "$source_metadata" \
    --argjson webSessionOrigins "$web_session_origins" \
    '{id: $id, name: $name, version: $version, lang: $lang, nsfw: $nsfw, author: $author, description: $description, contentRating: $contentRating, minAppVersion: $minAppVersion, icon: $icon} + $sourceMetadata + (if ($webSessionOrigins | length) > 0 then {webSessionOrigins: $webSessionOrigins} else {} end)' \
    > "$pkg_dir/manifest.json"
  
  # Required identity asset; preserve the actual filename and original bytes.
  cp "$src_path/$icon_name" "$pkg_dir/$icon_name"
  python3 "$ICON_VALIDATOR" --package-dir "$pkg_dir" >&2

  # Package as .koma (zip)
  local koma_file="$OUTPUT_DIR/sources/$name/${name}-${src_version}.koma"
  mkdir -p "$(dirname "$koma_file")"
  rm -f "$koma_file"
  local package_entries=(manifest.json source.wasm "$icon_name")
  (cd "$pkg_dir" && python3 "$SCRIPT_DIR/scripts/create-koma-archive.py" "$koma_file" "${package_entries[@]}")
  
  local size
  size=$(stat -c%s "$koma_file" 2>/dev/null || stat -f%z "$koma_file")
  log "  ✓ ${name}-${src_version}.koma ($(numfmt --to=iec "$size" 2>/dev/null || echo "${size}B"))"
  
  # Keep code attribution alongside the importable allowlisted package.
  # These files never become extra .koma entries; the delivery ZIP is an
  # archival/distribution artifact, not an App-import format.
  local license_name delivery_file
  local license_entries=()
  for license_name in LICENSE LICENSE-APACHE-2.0 NOTICE NOTICE.md; do
    if [[ -f "$src_path/$license_name" && ! -L "$src_path/$license_name" ]]; then
      cp "$src_path/$license_name" "$OUTPUT_DIR/sources/$name/$license_name" || return 1
      license_entries+=("$license_name")
    fi
  done
  if [[ "${#license_entries[@]}" -gt 0 ]]; then
    delivery_file="$OUTPUT_DIR/sources/$name/${name}-${src_version}-delivery.zip"
    (cd "$OUTPUT_DIR/sources/$name" && python3 "$SCRIPT_DIR/scripts/create-koma-archive.py" \
      --delivery "$delivery_file" "${name}-${src_version}.koma" "${license_entries[@]}") || return 1
    if [[ -n "$VERSION_TAG" ]]; then
      mkdir -p "$RELEASE_PACKAGE_DIR" || return 1
      cp "$delivery_file" "$RELEASE_PACKAGE_DIR/$(basename "$delivery_file")" || return 1
    fi
    log "  ✓ ${name}-${src_version}-delivery.zip (package + code attribution)"
  fi

  # Local/static indexes serve their package identity asset beneath the index
  # document. A tagged GitHub Release has a flat asset namespace instead, so
  # publish a unique filename and keep the index reference relative to its
  # own release download directory.
  local icon_path
  if [[ -n "$VERSION_TAG" ]]; then
    local release_icon_name="${name}-${icon_name}"
    mkdir -p "$RELEASE_ICON_DIR"
    cp "$pkg_dir/$icon_name" "$RELEASE_ICON_DIR/$release_icon_name"
    icon_path="$release_icon_name"
  else
    icon_path="sources/$name/$icon_name"
    cp "$pkg_dir/$icon_name" "$OUTPUT_DIR/sources/$name/$icon_name"
  fi
  cmp -s "$pkg_dir/$icon_name" "$src_path/$icon_name"

  # Determine pkg download URL/path
  local pkg_filename="${name}-${src_version}.koma"
  local pkg_url
  if [[ -n "$VERSION_TAG" ]]; then
    # GitHub Release assets share the index document's flat download directory.
    # Keep this relative so Koma applies the same directory/origin containment
    # policy to packages and icons.
    mkdir -p "$RELEASE_PACKAGE_DIR"
    cp "$koma_file" "$RELEASE_PACKAGE_DIR/$pkg_filename"
    pkg_url="$pkg_filename"
  else
    pkg_url="sources/${name}/${pkg_filename}"
  fi

  # Both distribution paths serve these archive bytes. The full archive digest
  # lets Koma retry another address of the same release without changing packages.
  local pkg_sha256
  pkg_sha256="$(shasum -a 256 < "$koma_file")" || return 1
  pkg_sha256="${pkg_sha256%% *}"
  local distribution
  distribution="$(jq -ce '.distribution // {available: true} |
    select(type == "object" and (.available | type == "boolean") and
      ((.reason == null) or (.reason | type == "string")))' "$src_path/metadata.json")"
  # Output index entry JSON to stdout (only line on stdout)
  jq -n \
    --arg id "$src_id" \
    --arg name "$src_name" \
    --arg version "$src_version" \
    --arg lang "$src_lang" \
    --argjson nsfw "$nsfw" \
    --arg author "$src_author" \
    --arg description "$src_desc" \
    --arg contentRating "$src_content_rating" \
    --arg pkg "$pkg_url" \
    --arg sha256 "$pkg_sha256" \
    --arg icon "$icon_path" \
    --arg minAppVersion "$min_app_version" \
    --argjson sourceMetadata "$source_metadata" \
    --argjson distribution "$distribution" \
    '{id: $id, name: $name, version: $version, lang: $lang, nsfw: $nsfw, author: $author, description: $description, contentRating: $contentRating, pkg: $pkg, sha256: $sha256, icon: $icon, minAppVersion: $minAppVersion} + ($sourceMetadata | del(.mihonImport, .comments)) + $distribution'
}

validate_index_packages() {
  local index_file="$OUTPUT_DIR/index.json"
  local pkg_path expected_path
  local failures=0

  while IFS= read -r pkg_path; do
    if [[ -z "$pkg_path" || "$pkg_path" == "null" ]]; then
      log "ERROR: index entry has empty pkg"
      failures=$((failures + 1))
      continue
    fi

    if [[ -n "$VERSION_TAG" ]]; then
      if [[ "$pkg_path" == */* || "$pkg_path" != *.koma ]]; then
        log "ERROR: release package path must be a flat unique Koma asset: $pkg_path"
        failures=$((failures + 1))
        continue
      fi
      expected_path="$RELEASE_PACKAGE_DIR/$pkg_path"
    else
      if [[ "$pkg_path" == /* || "$pkg_path" =~ ^[A-Za-z][A-Za-z0-9+.-]*: ||
        "$pkg_path" == ../* || "$pkg_path" == */../* ]]; then
        log "ERROR: pkg path escapes dist: $pkg_path"
        failures=$((failures + 1))
        continue
      fi
      expected_path="$OUTPUT_DIR/$pkg_path"
    fi

    if [[ ! -f "$expected_path" ]]; then
      log "ERROR: index package path does not exist in build output: $pkg_path"
      failures=$((failures + 1))
    fi
  done < <(jq -r '.[].pkg' "$index_file")

  if [[ "$failures" -gt 0 ]]; then
    return 1
  fi

  log "  ✓ package paths resolve under dist"
}

validate_index_icons() {
  local index_file="$OUTPUT_DIR/index.json"
  local icon_path expected_path
  local failures=0

  while IFS= read -r icon_path; do
    if [[ -z "$icon_path" || "$icon_path" == "null" ]]; then
      log "ERROR: index entry requires a non-empty icon"
      failures=$((failures + 1))
      continue
    fi
    if [[ -n "$VERSION_TAG" ]]; then
      if [[ ! "$icon_path" =~ ^[a-zA-Z0-9_-]+-icon\.(png|jpg|jpeg|gif|webp|ico)$ ]]; then
        log "ERROR: release icon path must be a flat unique image asset: $icon_path"
        failures=$((failures + 1))
        continue
      fi
      expected_path="$RELEASE_ICON_DIR/$icon_path"
    else
      if [[ ! "$icon_path" =~ ^sources/[a-zA-Z0-9_-]+/icon\.(png|jpg|jpeg|gif|webp|ico)$ ]]; then
        log "ERROR: static index icon path is invalid: $icon_path"
        failures=$((failures + 1))
        continue
      fi
      expected_path="$OUTPUT_DIR/$icon_path"
    fi
    if [[ ! -f "$expected_path" ]]; then
      log "ERROR: index icon path does not exist in build output: $icon_path"
      failures=$((failures + 1))
    elif ! python3 "$ICON_VALIDATOR" --icon "$expected_path" >&2; then
      failures=$((failures + 1))
    fi
  done < <(jq -r '.[].icon' "$index_file")

  if [[ "$failures" -gt 0 ]]; then
    return 1
  fi

  log "  ✓ icon paths resolve in build output"
}

# Main
if [[ -n "$RUNNER_FROM_ENV" ]]; then
  if [[ ! -f "$DEV_RUNNER" || ! -x "$DEV_RUNNER" ]]; then
    log "ERROR: supplied DEV_RUNNER is not an executable file: $DEV_RUNNER"; exit 1
  fi
else
  log "▸ Building dev runner..."
  cargo build --locked --release -p koma-source-dev >&2
fi

if [[ "$PACKAGE_ONLY" != 1 ]]; then
log "▸ Building all selected WASM sources..."
# Site-owned compiler requirements are data; the common profiles remain fixed.
ordinary_crates=()
for name in $(compiled_source_names); do
  dir="$(source_crate_dir "$name")"
  crate="$(sed -nE 's/^name[[:space:]]*=[[:space:]]*"([^"]+)".*/\1/p' "$SOURCES_DIR/$dir/Cargo.toml")"
  metadata="$SOURCES_DIR/$dir/metadata.json"
  if [[ -f "$metadata" ]]; then
    stack="$(jq -er '.wasmBuild.stackBytes // 0 | select(type == "number" and . >= 0 and floor == .)' "$metadata")"
    size="$(jq -r '.wasmBuild.optimizeForSize // false' "$metadata")"
  else
    # The SDK teaching demo is compiled for coverage but never distributed.
    stack=0
    size=false
  fi
  if [[ "$size" == "true" ]]; then
    CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS="${CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS:+$CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS }-C target-feature=-reference-types -C link-arg=--strip-all" \
    CARGO_PROFILE_RELEASE_PANIC=abort CARGO_PROFILE_RELEASE_LTO=true CARGO_PROFILE_RELEASE_OPT_LEVEL=z \
    cargo build --locked --release --target wasm32-unknown-unknown -p "$crate" >&2
  elif [[ "$stack" -gt 0 ]]; then
    CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS="${CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS:+$CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS }-C target-feature=-reference-types -C link-arg=--strip-all" \
    cargo rustc --locked --release --target wasm32-unknown-unknown -p "$crate" -- \
      -C link-arg=-z -C "link-arg=stack-size=$stack" >&2
  else
    ordinary_crates+=(-p "$crate")
  fi
done
if [[ "${#ordinary_crates[@]}" -gt 0 ]]; then
  CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS="${CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS:+$CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS }-C target-feature=-reference-types -C link-arg=--strip-all" \
  cargo build --locked --release --target wasm32-unknown-unknown "${ordinary_crates[@]}" >&2
fi
fi
if [[ "$COMPILE_ONLY" == 1 ]]; then exit 0; fi

log "▸ Validating package identity assets..."
validate_selected_source_icons
mkdir -p "$OUTPUT_DIR/sources"

INDEX_ENTRIES=()

for name in $(selected_source_names | sort); do
  json=$(build_source "$name")
  INDEX_ENTRIES+=("$json")
done

# Discovery availability is declared by each source and never deletes its package.
printf '%s\n' "${INDEX_ENTRIES[@]}" | jq -s '.' > "$OUTPUT_DIR/catalogue.json"

# Generate index.json
log ""
log "▸ Generating index.json..."
jq '[.[] | select(.available) | del(.available, .reason)]' "$OUTPUT_DIR/catalogue.json" > "$OUTPUT_DIR/index.json"
count=$(jq 'length' "$OUTPUT_DIR/index.json")
log "  ✓ index.json ($count sources)"

# Optional repository identity is a separate asset: the install index remains
# an array so existing Koma versions and independent index consumers keep working.
if [[ -f "$SCRIPT_DIR/repo.json" ]]; then
  jq -e 'type == "object" and (.meta | type == "object") and
    ((.meta.name == null) or (.meta.name | type == "string")) and
    ((.meta.website == null) or ((.meta.website | type == "string") and (.meta.website | test("^https?://"))))' \
    "$SCRIPT_DIR/repo.json" > /dev/null
  cp "$SCRIPT_DIR/repo.json" "$OUTPUT_DIR/repo.json"
else
  # Do not publish stale identity when an independent repository removes it.
  rm -f "$OUTPUT_DIR/repo.json"
fi

# Staging is retained; never remove unrelated existing distribution artifacts.

validate_index_packages
validate_index_icons

log ""
log "Done. Output in $OUTPUT_DIR/"
