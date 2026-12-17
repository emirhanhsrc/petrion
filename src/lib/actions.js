import { t } from './i18n.js';
import { isMac, isWindows } from './platform.js';

// Ready-made actions, run by `src-tauri/src/platform/actions.rs`.
export const PREFIX = 'perion:';

export const ACTION_GROUPS = [
  [t('Bilgisayar kontrolü'), [
    ['lock', t('Ekranı kilitle')],
    ['display_off', t('Monitörü kapat')],
    ['sleep', t('Mac’i uykuya al')],
    ['volume_half', t('Sesi yarıya getir')],
    ['mute', t('Sessize al / aç')],
    ['mic', t('Mikrofonu sustur / aç')],
    ['screenshot', t('Ekran görüntüsü al')],
    ['next_window', t('Sonraki pencereye geç')],
    ['show_desktop', t('Masaüstünü göster')],
  ]],
  [t('Günlük kullanım'), [
    ['calculator', t('Hesap makinesini aç')],
    ['calendar', t('Takvimi aç')],
    ['note', t('Hızlı not oluştur')],
    ['reminder', t('Hatırlatıcı ekle')],
    ['find_download', t('İndirilenlerde dosya ara')],
    ['clipboard', t('Pano geçmişini göster')],
    ['translate', t('Seçili metni Google Çeviri’de aç')],
    ['qr', t('Panodaki metinden QR kod üret')],
    ['pdf', t('Seçili dosyayı PDF yap')],
    ['screen_record', t('Ekran kaydı araçlarını aç')],
  ]],
  [t('İnternet ve tarayıcı'), [
    ['new_tab', t('Yeni tarayıcı sekmesi')],
    ['private_window', t('Gizli pencere aç')],
    ['downloads', t('İndirilenleri aç')],
    ['close_tab', t('Aktif sekmeyi kapat')],
    ['google', t('Google’ı aç')],
    ['copy_link', t('Sayfanın bağlantısını kopyala')],
    ['reload', t('Sayfayı yenile')],
    ['reader', t('Okuma görünümü (Safari)')],
  ]],
  [t('Geliştirici araçları'), [
    ['vscode', t('VS Code’u aç')],
    ['terminal', t('Terminali aç')],
    ['git_status', t('Finder’daki klasörde git status')],
    ['git_pull', t('Finder’daki klasörde git pull')],
    ['dev_server', t('Finder’daki klasörde npm run dev')],
    ['localhost', t('Yerel projeyi tarayıcıda aç')],
    ['docker', t('Docker Desktop’ı aç')],
    ['postman', t('Postman’i aç')],
    ['github', t('Finder’daki klasörün GitHub reposunu aç')],
    ['ports', t('Kullanılan portları listele')],
  ]],
  [t('Eğlence ve medya'), [
    ['music_play', t('Müziği başlat')],
    ['track_next', t('Sonraki şarkı')],
    ['track_previous', t('Önceki şarkı')],
    ['music_pause', t('Müziği duraklat')],
    ['volume_up', t('Sesi yükselt')],
    ['youtube', t('YouTube’u aç')],
    ['movie', t('Film modu')],
    ['audiobook', t('Sesli kitap (Kitaplar)')],
  ]],
  [t('Akıllı otomasyonlar'), [
    ['work', t('İşe başla')],
    ['meeting', t('Toplantı')],
    ['focus', t('Odaklan')],
    ['break', t('Mola (5 dakika)')],
    ['presentation', t('Sunum')],
    ['night', t('Gece modu')],
    ['privacy', t('Gizlilik')],
    ['status', t('Acil durum')],
  ]],
];

const WINDOWS_ACTIONS = new Set([
  'lock', 'sleep', 'mute', 'screenshot', 'show_desktop', 'calculator', 'clipboard', 'screen_record',
  'new_tab', 'private_window', 'downloads', 'close_tab', 'google', 'reload', 'vscode', 'terminal',
  'music_play', 'music_pause', 'track_next', 'track_previous', 'volume_up', 'youtube',
]);
// Labels that name the Mac or a Mac app.
const WINDOWS_LABELS = { sleep: t('Bilgisayarı uykuya al'), music_play: t('Müziği başlat / duraklat') };

/** The groups this system can run. */
export const availableGroups = isMac ? ACTION_GROUPS : !isWindows ? [] : ACTION_GROUPS
  .map(([group, actions]) => [group, actions
    .filter(([id]) => WINDOWS_ACTIONS.has(id))
    .map(([id, label]) => [id, WINDOWS_LABELS[id] ?? label])])
  .filter(([, actions]) => actions.length > 0);

/** What to show for a stored choice: an action’s label, or the shortcut’s own name. */
export function actionLabel(value) {
  for (const [, actions] of availableGroups) {
    for (const [id, label] of actions) if (PREFIX + id === value) return label;
  }
  return value;
}
