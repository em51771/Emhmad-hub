let currentLang = localStorage.getItem('baytak_lang') || 'ar';

const I18N_EN = {
  nav: {
    home: 'Home',
    airdrop: 'Phone & Family',
    clipboard: 'Clipboard & Links',
    notes: 'Notes & PDF',
    vault: 'Vault & Security',
    images: 'Media & Maintenance',
    monitor: 'System & Network',
    pomodoro: 'Productivity',
    downloader: 'Fast Downloader',
    updates: 'Updates & Settings',
  },
  guide: 'User Guide',
  exit: 'Quit App',
  online: 'Online',
  offline: 'Offline',
  quickSearch: 'Quick search...',
  brandSub: 'Rust Hub · v5.1',
  homeStats: ['Today Focus', 'CPU Usage', 'Memory (RAM)', 'Local IP (LAN)'],
  homeSub: ['Pomodoro', 'Live monitor', 'Active usage', 'LAN / P2P'],
  homeHeading: 'Pinned tools & all apps (Rust-powered)',
  customize: 'Customize Home',
  favTitle: 'Pinned Favorites',
  allToolsTitle: 'All Tools',
  tools: {
    airdrop: ['Phone & Family (AirDrop)', 'Original-quality transfer, clipboard, remote & second screen'],
    clipboard: ['Universal Clipboard & Links', 'Last 100 items, instant search, pin & phone sync'],
    notes: ['Notes & PDF Library', 'Local Markdown + built-in PDF viewer with drag & drop'],
    vault: ['Password & 2FA/TOTP Vault', 'AES-256 encryption, TOTP codes & 20s clipboard auto-clear'],
    journal: ['Encrypted Journal & Time Capsule', 'AES-256 entries with optional future unlock date'],
    images: ['Batch Image Compressor', 'Convert PNG/JPG/WebP & strip EXIF metadata'],
    privacy: ['Privacy Shield & Files', 'Duplicate finder, SHA-256 checker & File Shredder'],
    cleaner: ['Temp File Cleaner', 'Clean temp & cache with full preview before delete'],
    monitor: ['System Monitor & Diagnostics', 'CPU / RAM / GPU + history & smart alerts'],
    connections: ['Active Connections Monitor', 'Inspect programs connected to the internet'],
    netanalyzer: ['Network Analyzer & Ping', 'LAN device scanner & latency check'],
    pomodoro: ['Pomodoro Timer', 'Desktop notifications & focus stats'],
    reminders: ['Smart Reminders', 'Desktop + optional Telegram bot alerts'],
    downloader: ['Fast Downloader', 'Multi-threaded HTTP Range downloader'],
    launcher: ['App Launcher', 'Raycast-style instant launcher (Ctrl+K)'],
    updates: ['Updates & Settings', 'GitHub auto-updates & local data folder'],
  },
  subtabs: {
    airdrop: 'AirDrop & Phone',
    fileserver: 'Share Folder',
    p2p: 'P2P Transfer',
    lanchat: 'LAN Chat',
    clipboard: 'Clipboard History',
    bookmarks: 'Bookmarks',
    notes: 'Notes (Markdown)',
    pdfs: 'PDF Library',
    vault: 'Passwords & 2FA',
    journal: 'Journal & Time Capsule',
    images: 'Image Tools',
    privacy: 'Privacy Shield',
    cleaner: 'Temp Cleaner',
    monitor: 'Resources & Diagnostics',
    connections: 'Connections',
    netanalyzer: 'LAN & Ping',
    pomodoro: 'Pomodoro',
    reminders: 'Reminders & Telegram',
  },
  greet: ['Good morning', 'Good afternoon', 'Good evening'],
  onbTitle: 'Welcome to Baytak Hub!',
  onbSub: 'A quick guide to every tool and how to use it from PC or phone:',
  onbStart: 'Got it, let’s start!',
};

const TOOLS = [
  { id: 'airdrop', icon: '📲', title: 'الجوال والعائلة (AirDrop)', desc: 'صور وفيديو بجودة أصلية + حافظة + ريموت + شاشة ثانية' },
  { id: 'clipboard', icon: '📋', title: 'الحافظة الموحدة والروابط', desc: 'آخر 100 نسخة + بحث + تثبيت + مزامنة الجوال' },
  { id: 'notes', icon: '📝', title: 'الملاحظات و PDF', desc: 'Markdown + مكتبة وعارض PDF بالسحب والإفلات' },
  { id: 'vault', icon: '🔐', title: 'خزنة كلمات المرور و 2FA', desc: 'تشفير AES-256 + رموز TOTP + مسح حافظة تلقائي' },
  { id: 'journal', icon: '🔒', title: 'اليوميات وكبسولة الوقت', desc: 'خواطر مشفرة بـ AES-256 وقفل بتاريخ مستقبلي' },
  { id: 'images', icon: '🎬', title: 'ضاغط ومحول الصور', desc: 'تحويل PNG/JPG/WebP + مسح EXIF للخصوصية' },
  { id: 'privacy', icon: '🛡️', title: 'درع الخصوصية والملفات', desc: 'مكررات + SHA-256 + حذف آمن Shredder' },
  { id: 'cleaner', icon: '🧹', title: 'تنظيف الملفات', desc: 'حذف المؤقت والكاش مع معاينة' },
  { id: 'monitor', icon: '📊', title: 'مراقب الموارد والتشخيص', desc: 'CPU / RAM / GPU + سجل وتشخيص ذكي' },
  { id: 'connections', icon: '🔐', title: 'مراقب الاتصالات', desc: 'معرفة البرامج المتصلة بالإنترنت' },
  { id: 'netanalyzer', icon: '📡', title: 'محلل الشبكة و Ping', desc: 'كشف أجهزة الواي فاي وقياس الاستجابة' },
  { id: 'pomodoro', icon: '⏱️', title: 'مؤقت بومودورو', desc: 'إشعارات سطح مكتب + إحصائيات تركيز' },
  { id: 'reminders', icon: '🔔', title: 'مركز التنبيهات والمواعيد', desc: 'سطح مكتب + بوت تيليجرام للأدوية والفواتير' },
  { id: 'downloader', icon: '⚡', title: 'التحميل السريع', desc: 'تحميل متعدد الخيوط Multi-threaded' },
  { id: 'launcher', icon: '🚀', title: 'مشغل التطبيقات', desc: 'مثل Raycast / Alfred باختصار Ctrl+K' },
  { id: 'updates', icon: '⚙️', title: 'التحديثات والإعدادات', desc: 'تحديثات GitHub التلقائية ومسار البيانات' },
];

const HUB_GROUPS = [
  { nav: 'airdrop', tabs: [
    { id: 'airdrop', label: '📲 AirDrop والجوال' },
    { id: 'fileserver', label: '🌐 مشاركة مجلد' },
    { id: 'p2p', label: '📡 نقل P2P' },
    { id: 'lanchat', label: '💬 دردشة العائلة' },
  ]},
  { nav: 'clipboard', tabs: [
    { id: 'clipboard', label: '📋 تاريخ الحافظة الموحد' },
    { id: 'bookmarks', label: '🔖 محفظة الروابط' },
  ]},
  { nav: 'notes', tabs: [
    { id: 'notes', label: '📝 الملاحظات (Markdown)' },
    { id: 'pdfs', label: '📄 مكتبة PDF' },
  ]},
  { nav: 'vault', tabs: [
    { id: 'vault', label: '🔐 كلمات المرور و 2FA' },
    { id: 'journal', label: '🔒 اليوميات وكبسولة الوقت' },
  ]},
  { nav: 'images', tabs: [
    { id: 'images', label: '🎬 ضاغط ومحول الصور' },
    { id: 'privacy', label: '🛡️ درع الخصوصية والملفات' },
    { id: 'cleaner', label: '🧹 تنظيف الملفات المؤقتة' },
  ]},
  { nav: 'monitor', tabs: [
    { id: 'monitor', label: '📊 مراقب الموارد والتشخيص' },
    { id: 'connections', label: '🔐 مراقب الاتصالات' },
    { id: 'netanalyzer', label: '📡 محلل الشبكة و Ping' },
  ]},
  { nav: 'pomodoro', tabs: [
    { id: 'pomodoro', label: '⏱️ مؤقت بومودورو' },
    { id: 'reminders', label: '🔔 التنبيهات وتيليجرام' },
  ]},
];

let currentView = 'home';
let allBookmarks = [];
let allPdfs = [];
let activePdfId = null;
let allConns = [];
let selectedTemplate = 'rust-cli';
let cpuHistory = [];
let ramHistory = [];
let lastRx = null, lastTx = null, lastNetTime = null;
let monTimer = null, dlTimer = null, chatTimer = null, p2pTimer = null;

function ipcSend(msg) {
  if (window.ipc && typeof window.ipc.postMessage === 'function') {
    window.ipc.postMessage(msg);
  }
}

function toast(msg, kind = '') {
  const box = document.getElementById('toasts');
  const el = document.createElement('div');
  let inferred = kind;
  if (!inferred) {
    if (msg.includes('❌') || msg.includes('خطأ') || msg.includes('فشل') || msg.includes('تعذر')) inferred = 'error';
    else if (msg.includes('⚠️') || msg.includes('تحذير')) inferred = 'warning';
    else if (msg.includes('✅') || msg.includes('🎉') || msg.includes('نجاح')) inferred = 'success';
  }
  el.className = 'toast' + (inferred ? ' ' + inferred : '');
  el.textContent = msg;
  box.appendChild(el);
  setTimeout(() => el.remove(), 3500);
}

function uiConfirm(message) {
  return new Promise(resolve => {
    const modal = document.getElementById('confirmModal');
    const txt = document.getElementById('confirmModalText');
    const okBtn = document.getElementById('confirmModalOk');
    const cancelBtn = document.getElementById('confirmModalCancel');
    txt.textContent = message;
    modal.classList.add('open');
    const cleanup = (val) => {
      modal.classList.remove('open');
      okBtn.onclick = null;
      cancelBtn.onclick = null;
      resolve(val);
    };
    okBtn.onclick = () => cleanup(true);
    cancelBtn.onclick = () => cleanup(false);
  });
}

async function api(url, opts = {}) {
  try {
    const res = await fetch(url, opts);
    if (!res.ok) {
      throw new Error(`HTTP ${res.status}`);
    }
    return await res.json();
  } catch (err) {
    toast('تعذر الاتصال بخادم Rust المحلي — تأكد أن mhammad_hub.exe يعمل.');
    throw err;
  }
}

function esc(s) {
  return String(s ?? '').replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
}

function getToolText(t) {
  if (currentLang === 'en' && I18N_EN.tools[t.id]) {
    return { title: I18N_EN.tools[t.id][0], desc: I18N_EN.tools[t.id][1] };
  }
  return { title: t.title, desc: t.desc };
}

function getSubtabLabel(t) {
  if (currentLang === 'en' && I18N_EN.subtabs[t.id]) {
    const emoji = t.label.split(' ')[0];
    return `${emoji} ${I18N_EN.subtabs[t.id]}`;
  }
  return t.label;
}

function applyLanguage() {
  const isEn = currentLang === 'en';
  document.documentElement.lang = isEn ? 'en' : 'ar';
  document.documentElement.dir = isEn ? 'ltr' : 'rtl';
  const btn = document.getElementById('langToggleBtn');
  if (btn) btn.textContent = isEn ? 'عربي' : 'EN';
  const sub = document.getElementById('brandSub');
  if (sub) sub.textContent = isEn ? I18N_EN.brandSub : 'بيتك هب · v5.1';

  document.querySelectorAll('.sidebar .nav-item[data-view]').forEach(el => {
    const key = el.dataset.view;
    const lbl = el.querySelector('.nav-label');
    if (!lbl) return;
    if (!el.dataset.arLabel) el.dataset.arLabel = lbl.textContent;
    lbl.textContent = isEn && I18N_EN.nav[key] ? I18N_EN.nav[key] : el.dataset.arLabel;
  });

  // Update guide & quit buttons
  const guideBtn = document.querySelector('.sidebar .nav-item:not([data-view]) .nav-label');
  if (guideBtn) {
    if (!guideBtn.dataset.arLabel) guideBtn.dataset.arLabel = guideBtn.textContent;
    guideBtn.textContent = isEn ? I18N_EN.guide : guideBtn.dataset.arLabel;
  }
  const quitBtn = document.querySelector('.sidebar-footer .nav-label');
  if (quitBtn) {
    if (!quitBtn.dataset.arLabel) quitBtn.dataset.arLabel = quitBtn.textContent;
    quitBtn.textContent = isEn ? I18N_EN.exit : quitBtn.dataset.arLabel;
  }

  // Quick search label
  const qs = document.querySelector('.launcher-trigger span:first-child');
  if (qs) {
    if (!qs.dataset.arLabel) qs.dataset.arLabel = qs.textContent;
    qs.textContent = isEn ? `🔎 ${I18N_EN.quickSearch}` : qs.dataset.arLabel;
  }

  // Home stat labels
  document.querySelectorAll('#view-home .stat-card').forEach((card, i) => {
    const l = card.querySelector('.stat-label');
    const s = card.querySelector('.stat-sub');
    if (l) {
      if (!l.dataset.arLabel) l.dataset.arLabel = l.textContent;
      l.textContent = isEn ? I18N_EN.homeStats[i] : l.dataset.arLabel;
    }
    if (s) {
      if (!s.dataset.arLabel) s.dataset.arLabel = s.textContent;
      s.textContent = isEn ? I18N_EN.homeSub[i] : s.dataset.arLabel;
    }
  });

  // Refresh home heading, tiles, subtabs, topbar title, and clock
  const hh = document.querySelector('#view-home h3');
  if (hh) {
    if (!hh.dataset.arLabel) hh.dataset.arLabel = hh.textContent;
    hh.textContent = isEn ? I18N_EN.homeHeading : hh.dataset.arLabel;
  }
  const custBtn = document.querySelector('button[onclick="toggleCustomizeHome()"]');
  if (custBtn) {
    if (!custBtn.dataset.arLabel) custBtn.dataset.arLabel = custBtn.textContent;
    custBtn.textContent = isEn ? `⚙️ ${I18N_EN.customize}` : custBtn.dataset.arLabel;
  }
  const onbH = document.querySelector('#onboardingModal h2');
  const onbP = document.querySelector('#onboardingModal p.muted');
  const onbB = document.querySelector('#onboardingModal button.btn');
  if (onbH) {
    if (!onbH.dataset.arLabel) onbH.dataset.arLabel = onbH.textContent;
    onbH.textContent = isEn ? I18N_EN.onbTitle : onbH.dataset.arLabel;
  }
  if (onbP) {
    if (!onbP.dataset.arLabel) onbP.dataset.arLabel = onbP.textContent;
    onbP.textContent = isEn ? I18N_EN.onbSub : onbP.dataset.arLabel;
  }
  if (onbB) {
    if (!onbB.dataset.arLabel) onbB.dataset.arLabel = onbB.textContent;
    onbB.textContent = isEn ? I18N_EN.onbStart : onbB.dataset.arLabel;
  }

  renderHomeTiles();
  const group = HUB_GROUPS.find(g => g.tabs.some(t => t.id === currentView));
  const subBar = document.getElementById('hubSubTabs');
  if (group && subBar) {
    subBar.innerHTML = group.tabs.map(t =>
      `<button class="hub-subtab ${t.id === currentView ? 'active' : ''}" onclick="switchView('${t.id}')">${getSubtabLabel(t)}</button>`
    ).join('');
  }
  const tool = TOOLS.find(t => t.id === currentView);
  const topTitle = document.getElementById('topbarTitle');
  if (topTitle) {
    topTitle.textContent = tool
      ? `${tool.icon} ${getToolText(tool).title}`
      : (isEn ? '🏠 Home' : '🏠 الرئيسية');
  }
  if (typeof updateGreetingClock === 'function') updateGreetingClock();
  const stTxt = document.getElementById('serverStatusText');
  if (stTxt) {
    const offline = document.getElementById('serverStatusDot')?.classList.contains('offline');
    stTxt.textContent = isEn ? (offline ? I18N_EN.offline : I18N_EN.online) : (offline ? 'غير متصل' : 'متصل');
  }
}

function toggleLang() {
  currentLang = currentLang === 'ar' ? 'en' : 'ar';
  localStorage.setItem('baytak_lang', currentLang);
  applyLanguage();
}

function switchView(id) {
  currentView = id;
  const group = HUB_GROUPS.find(g => g.tabs.some(t => t.id === id));
  const navKey = group ? group.nav : id;
  document.querySelectorAll('.nav-item').forEach(b => b.classList.toggle('active', b.dataset.view === navKey));
  document.querySelectorAll('.view').forEach(v => v.classList.toggle('active', v.id === 'view-' + id));

  const subBar = document.getElementById('hubSubTabs');
  if (group) {
    subBar.innerHTML = group.tabs.map(t =>
      `<button class="hub-subtab ${t.id === id ? 'active' : ''}" onclick="switchView('${t.id}')">${getSubtabLabel(t)}</button>`
    ).join('');
    subBar.classList.add('show');
  } else {
    subBar.classList.remove('show');
    subBar.innerHTML = '';
  }

  const tool = TOOLS.find(t => t.id === id);
  document.getElementById('topbarTitle').textContent = tool
    ? `${tool.icon} ${getToolText(tool).title}`
    : (currentLang === 'en' ? '🏠 Home' : '🏠 الرئيسية');

  if (id === 'home') loadHome();
  if (id === 'pomodoro') loadPomoStats();
  if (id === 'reminders') loadReminders();
  if (id === 'updates') { loadUpdaterInfo(); loadBackups(); loadPlugins(); }
  if (id === 'clipboard') loadClipboard();
  if (id === 'airdrop') loadAirDrop();
  if (id === 'notes') loadNotes();
  if (id === 'bookmarks') loadBookmarks();
  if (id === 'journal') checkJournalStatus();
  if (id === 'vault') checkVaultStatus();
  if (id === 'pdfs') loadPdfs();
  if (id === 'launcher') searchLauncherTab();
  if (id === 'monitor') { loadMonitor(); loadDiagnostics(); }
  if (id === 'netanalyzer') { scanLanDevices(); runPingTest(); }
  if (id === 'connections') loadConnections();
  if (id === 'fileserver') loadFileServerStatus();
  if (id === 'p2p') loadP2P();
  if (id === 'downloader') loadDownloads();
  if (id === 'lanchat') loadChat();
}

document.querySelectorAll('.nav-item').forEach(btn => {
  btn.addEventListener('click', () => switchView(btn.dataset.view));
});

// ===== THEME SWITCHER =====
function setTheme(theme) {
  document.documentElement.setAttribute('data-theme', theme);
  localStorage.setItem('mhammad_theme', theme);
  document.querySelectorAll('.theme-swatch').forEach(el => {
    el.classList.toggle('active', el.dataset.t === theme);
  });
}
setTheme(localStorage.getItem('mhammad_theme') || 'dark');

function setCustomAccent(hex) {
  document.documentElement.style.setProperty('--accent', hex);
  localStorage.setItem('baytak_accent', hex);
}
const savedAccent = localStorage.getItem('baytak_accent');
if (savedAccent) {
  document.documentElement.style.setProperty('--accent', savedAccent);
  const ap = document.getElementById('accentPicker');
  if (ap) ap.value = savedAccent;
}

// ===== CUSTOMIZABLE HOME TILES =====
let homePrefs = JSON.parse(localStorage.getItem('mhammad_home_prefs') || 'null') || {
  favs: ['clipboard', 'airdrop', 'pomodoro'],
  hidden: []
};
function saveHomePrefs() {
  localStorage.setItem('mhammad_home_prefs', JSON.stringify(homePrefs));
}
function toggleHomeFav(id, e) {
  if (e) e.stopPropagation();
  const idx = homePrefs.favs.indexOf(id);
  if (idx >= 0) homePrefs.favs.splice(idx, 1);
  else homePrefs.favs.push(id);
  saveHomePrefs();
  renderHomeTiles();
}
function toggleHomeHidden(id) {
  const idx = homePrefs.hidden.indexOf(id);
  if (idx >= 0) homePrefs.hidden.splice(idx, 1);
  else homePrefs.hidden.push(id);
  saveHomePrefs();
  renderHomeTiles();
}
function toggleCustomizeHome() {
  const p = document.getElementById('homeCustomizePanel');
  p.style.display = p.style.display === 'none' ? 'block' : 'none';
  renderHomeTiles();
}
function tileHtml(t) {
  const isFav = homePrefs.favs.includes(t.id);
  const txt = getToolText(t);
  return `
    <div class="home-tile" onclick="switchView('${t.id}')">
      <button class="tile-fav-btn ${isFav ? 'pinned' : ''}" onclick="toggleHomeFav('${t.id}', event)" title="${isFav ? 'Remove favorite' : 'Pin favorite'}">${isFav ? '⭐' : '☆'}</button>
      <div class="icon">${t.icon}</div>
      <div class="title">${txt.title}</div>
      <div class="desc">${txt.desc}</div>
    </div>`;
}
function renderHomeTiles() {
  const favTools = TOOLS.filter(t => homePrefs.favs.includes(t.id) && !homePrefs.hidden.includes(t.id));
  const otherTools = TOOLS.filter(t => !homePrefs.hidden.includes(t.id));
  const favSection = document.getElementById('homeFavSection');
  if (favTools.length) {
    favSection.style.display = 'block';
    document.getElementById('homeFavTiles').innerHTML = favTools.map(tileHtml).join('');
  } else {
    favSection.style.display = 'none';
  }
  document.getElementById('homeTiles').innerHTML = otherTools.map(tileHtml).join('');
  document.getElementById('homeCustomizeGrid').innerHTML = TOOLS.map(t => {
    const shown = !homePrefs.hidden.includes(t.id);
    const txt = getToolText(t);
    return `<label class="list-item" style="cursor:pointer;padding:8px 10px">
      <span style="display:flex;align-items:center;gap:6px"><input type="checkbox" ${shown ? 'checked' : ''} onchange="toggleHomeHidden('${t.id}')" style="width:auto" /> ${t.icon} ${txt.title}</span>
    </label>`;
  }).join('');
}
renderHomeTiles();

// ===== HEALTH CHECK & CLEAN SHUTDOWN =====
async function checkServerHealth() {
  const dot = document.getElementById('serverStatusDot');
  const txt = document.getElementById('serverStatusText');
  try {
    const res = await fetch('/api/health', { cache: 'no-store' });
    if (res.ok) {
      dot.classList.remove('offline');
      txt.textContent = 'متصل';
      return;
    }
  } catch {}
  dot.classList.add('offline');
  txt.textContent = 'غير متصل';
}
setInterval(checkServerHealth, 5000);
checkServerHealth();

async function shutdownApp() {
  if (!(await uiConfirm(currentLang === 'en' ? 'Quit Baytak Hub completely?' : 'إغلاق Baytak Hub بالكامل؟'))) return;
  try {
    await fetch('/api/shutdown', { method: 'POST' });
    ipcSend('win_quit');
    toast('جاري الإغلاق النظيف...');
  } catch {
    ipcSend('win_quit');
  }
}

// ===== GLOBAL DRAG & DROP =====
let dragCounter = 0;
const dropOverlay = document.getElementById('dropOverlay');
window.addEventListener('dragenter', e => {
  if (e.dataTransfer && [...e.dataTransfer.types].includes('Files')) {
    e.preventDefault();
    dragCounter++;
    dropOverlay.classList.add('show');
  }
});
window.addEventListener('dragover', e => { e.preventDefault(); });
window.addEventListener('dragleave', () => {
  dragCounter--;
  if (dragCounter <= 0) {
    dragCounter = 0;
    dropOverlay.classList.remove('show');
  }
});
window.addEventListener('drop', async e => {
  e.preventDefault();
  dragCounter = 0;
  dropOverlay.classList.remove('show');
  const files = [...(e.dataTransfer?.files || [])];
  if (!files.length) return;

  const pdfs = files.filter(f => f.name.toLowerCase().endsWith('.pdf'));
  const others = files.filter(f => !f.name.toLowerCase().endsWith('.pdf'));

  if (pdfs.length && currentView !== 'airdrop') {
    for (const f of pdfs) {
      const fd = new FormData();
      fd.append('file', f);
      fd.append('category', 'عام');
      await fetch('/api/pdfs/upload', { method: 'POST', body: fd });
    }
    toast(`تم إضافة ${pdfs.length} ملف PDF إلى مكتبة PDF ✅`);
    switchView('pdfs');
  }
  const toAirDrop = currentView === 'airdrop' ? files : others;
  if (toAirDrop.length) {
    const fd = new FormData();
    for (const f of toAirDrop) fd.append('files', f);
    await fetch('/api/airdrop/upload', { method: 'POST', body: fd });
    toast(`تم إرسال ${toAirDrop.length} ملف إلى AirDrop للجوال ✅`);
    switchView('airdrop');
  }
});

async function loadHome() {
  try {
    const [pomo, mon, p2p, ad, rem, clip, net] = await Promise.all([
      api('/api/pomodoro/stats'),
      api('/api/monitor'),
      api('/api/p2p/status'),
      api('/api/airdrop/status'),
      api('/api/reminders').catch(() => ({ reminders: [] })),
      api('/api/clipboard').catch(() => ({ items: [] })),
      api('/api/net/scan').catch(() => ({ count: 0 })),
    ]);
    document.getElementById('homeFocusMin').textContent = `${pomo.today_minutes} د`;
    document.getElementById('homeCpu').textContent = `${mon.cpu_usage.toFixed(0)}%`;
    document.getElementById('homeRam').textContent = `${mon.ram_percent.toFixed(0)}%`;
    document.getElementById('homeIp').textContent = p2p.local_ip || '--';
    const qrMini = document.getElementById('homeQrMini');
    if (qrMini && ad.qr_svg) {
      qrMini.innerHTML = ad.qr_svg.replace(/<svg /, '<svg style="width:100%;height:100%" ');
    }
    const qrUrl = document.getElementById('homeQrUrl');
    if (qrUrl && ad.url) qrUrl.textContent = ad.url;

    const nextRem = (rem.reminders || []).find(r => r.enabled);
    const remEl = document.getElementById('homeNextRem');
    if (remEl) remEl.textContent = nextRem ? `${nextRem.time} · ${nextRem.title}` : (currentLang === 'en' ? 'No active reminders' : 'لا توجد تنبيهات نشطة');

    const lastClip = (clip.items || [])[0];
    const clipEl = document.getElementById('homeLastClip');
    if (clipEl) clipEl.textContent = lastClip ? lastClip.text.slice(0, 80) : '--';

    const lanEl = document.getElementById('homeLanCount');
    if (lanEl) lanEl.textContent = currentLang === 'en' ? `Wi-Fi devices: ${net.count || 0}` : `أجهزة الواي فاي: ${net.count || 0}`;
  } catch {}
}

async function activateMode(mode) {
  if (mode === 'work') {
    setPomoMode('work', 25);
    togglePomo();
    toast(currentLang === 'en' ? 'Work mode started (Pomodoro 25m) 💼' : 'تم تفعيل وضع العمل (بومودورو 25 د) 💼');
  } else if (mode === 'game') {
    await api('/api/clipboard/pause', { method: 'POST' }).catch(() => {});
    switchView('monitor');
    toast(currentLang === 'en' ? 'Game mode active — live monitor open 🎮' : 'تم تفعيل وضع الألعاب — مراقب الأداء جاهز 🎮');
  } else if (mode === 'lock') {
    await api('/api/remote/action', {
      method: 'POST', headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ action: 'lock' })
    });
  }
}

// ===== 1. POMODORO =====
let pomoMode = 'work', pomoDuration = 25 * 60, pomoRemaining = 25 * 60, pomoInterval = null;

function setPomoMode(mode, mins) {
  stopPomoInterval();
  pomoMode = mode;
  pomoDuration = mins * 60;
  pomoRemaining = pomoDuration;
  const labels = { work: 'جلسة تركيز', short: 'استراحة قصيرة', long: 'استراحة طويلة' };
  document.getElementById('pomoModeText').textContent = labels[mode] || 'تركيز';
  updatePomoUI();
}

function updatePomoUI() {
  const m = String(Math.floor(pomoRemaining / 60)).padStart(2, '0');
  const s = String(pomoRemaining % 60).padStart(2, '0');
  document.getElementById('pomoDisplay').textContent = `${m}:${s}`;
  const pct = pomoDuration > 0 ? pomoRemaining / pomoDuration : 1;
  document.getElementById('pomoCircle').setAttribute('stroke-dashoffset', String(666 * (1 - pct)));
}

function stopPomoInterval() {
  if (pomoInterval) { clearInterval(pomoInterval); pomoInterval = null; }
  document.getElementById('pomoToggleBtn').textContent = '▶️ ابدأ';
}

function togglePomo() {
  if (pomoInterval) { stopPomoInterval(); return; }
  document.getElementById('pomoToggleBtn').textContent = '⏸️ إيقاف مؤقت';
  pomoInterval = setInterval(() => {
    pomoRemaining--;
    if (pomoRemaining <= 0) {
      pomoRemaining = 0;
      updatePomoUI();
      finishPomoNow();
    } else {
      updatePomoUI();
    }
  }, 1000);
}

function resetPomo() {
  stopPomoInterval();
  pomoRemaining = pomoDuration;
  updatePomoUI();
}

async function finishPomoNow() {
  stopPomoInterval();
  const minutes = Math.max(1, Math.round(pomoDuration / 60));
  const label = document.getElementById('pomoLabel').value.trim() || 'جلسة تركيز';
  await api('/api/pomodoro/complete', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ mode: pomoMode, minutes, label, notify: true })
  });
  toast('تم حفظ الجلسة وإرسال إشعار سطح المكتب ✅');
  pomoRemaining = pomoDuration;
  updatePomoUI();
  loadPomoStats();
}

async function loadPomoStats() {
  const d = await api('/api/pomodoro/stats');
  document.getElementById('pomoTodayMin').textContent = d.today_minutes;
  document.getElementById('pomoWeekMin').textContent = d.week_minutes;
  document.getElementById('pomoTotalSess').textContent = d.total_sessions;
  const maxMin = Math.max(1, ...d.daily_breakdown.map(x => x.minutes));
  document.getElementById('pomoChart').innerHTML = d.daily_breakdown.map(x => `
    <div class="bar-col">
      <div class="bar-label">${x.minutes}</div>
      <div class="bar-fill" style="height:${Math.max(4, (x.minutes / maxMin) * 95)}px"></div>
      <div class="bar-label">${x.date.slice(5)}</div>
    </div>
  `).join('');
  document.getElementById('pomoRecent').innerHTML = d.recent_sessions.length
    ? d.recent_sessions.map(s => `<div class="list-item"><div><strong>${esc(s.label)}</strong><div class="muted">${s.completed_at}</div></div><span class="badge">${s.minutes} د</span></div>`).join('')
    : '<div class="muted">لا توجد جلسات محفوظة بعد.</div>';
}

// ===== 2. NOTES =====
async function loadNotes() {
  const q = document.getElementById('noteSearch').value.trim();
  const list = await api('/api/notes?q=' + encodeURIComponent(q));
  document.getElementById('notesList').innerHTML = list.length
    ? list.map(n => `
      <div class="list-item clickable" onclick="openNote('${esc(n.name)}')">
        <div style="min-width:0">
          <div style="font-weight:700;overflow:hidden;text-overflow:ellipsis;white-space:nowrap">${esc(n.title)}</div>
          <div class="muted" style="overflow:hidden;text-overflow:ellipsis;white-space:nowrap">${esc(n.snippet)}</div>
        </div>
      </div>`).join('')
    : '<div class="muted">لا توجد ملاحظات مطابقة.</div>';
}

async function openNote(name) {
  const d = await api('/api/notes/' + encodeURIComponent(name));
  if (d.ok) {
    document.getElementById('noteName').value = d.name;
    document.getElementById('noteEditor').value = d.content;
    renderMdPreview();
  }
}

function newNote() {
  document.getElementById('noteName').value = 'ملاحظة_' + new Date().toISOString().slice(11, 19).replace(/:/g, '') + '.md';
  document.getElementById('noteEditor').value = '# عنوان جديد\n\nاكتب ملاحظتك هنا...';
  renderMdPreview();
}

async function saveNote() {
  const name = document.getElementById('noteName').value.trim();
  const content = document.getElementById('noteEditor').value;
  if (!name) return toast('اكتب اسم الملف أولاً');
  const d = await api('/api/notes', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ name, content })
  });
  if (d.ok) { toast('تم حفظ الملاحظة ✅'); loadNotes(); }
  else toast('خطأ: ' + d.error);
}

async function deleteNote() {
  const name = document.getElementById('noteName').value.trim();
  if (!name || !(await uiConfirm('حذف الملاحظة ' + name + '؟'))) return;
  await api('/api/notes/' + encodeURIComponent(name), { method: 'DELETE' });
  document.getElementById('noteName').value = '';
  document.getElementById('noteEditor').value = '';
  renderMdPreview();
  loadNotes();
  toast('تم الحذف');
}

async function sendNoteToSecondScreen() {
  const title = document.getElementById('noteName').value.trim() || 'ملاحظة من الكمبيوتر';
  const note_text = document.getElementById('noteEditor').value.trim();
  if (!note_text) return toast('اكتب ملاحظة أولاً', 'warning');
  await api('/api/screen2/state', {
    method: 'POST', headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ title, note_text })
  });
  toast('تم إرسال الملاحظة إلى الشاشة الثانية في الجوال 🪞✅');
}

function renderMdPreview() {
  let md = esc(document.getElementById('noteEditor').value);
  md = md.replace(/```([\s\S]*?)```/g, '<pre><code>$1</code></pre>');
  md = md.replace(/^### (.*)$/gm, '<h3>$1</h3>');
  md = md.replace(/^## (.*)$/gm, '<h2>$1</h2>');
  md = md.replace(/^# (.*)$/gm, '<h1>$1</h1>');
  md = md.replace(/\*\*(.*?)\*\*/g, '<strong>$1</strong>');
  md = md.replace(/\*(.*?)\*/g, '<em>$1</em>');
  md = md.replace(/`([^`]+)`/g, '<code>$1</code>');
  md = md.replace(/^- (.*)$/gm, '• $1');
  md = md.replace(/\n/g, '<br/>');
  document.getElementById('notePreview').innerHTML = md;
}

// ===== 3. BOOKMARKS =====
async function loadBookmarks() {
  allBookmarks = await api('/api/bookmarks');
  const cats = [...new Set(allBookmarks.map(b => b.category))];
  const sel = document.getElementById('bmFilterCat');
  const cur = sel.value;
  sel.innerHTML = '<option value="">كل التصنيفات</option>' + cats.map(c => `<option value="${esc(c)}">${esc(c)}</option>`).join('');
  sel.value = cur;
  renderBookmarks();
}

function renderBookmarks() {
  const q = document.getElementById('bmSearch').value.toLowerCase();
  const cat = document.getElementById('bmFilterCat').value;
  const filtered = allBookmarks.filter(b =>
    (!cat || b.category === cat) &&
    (!q || b.title.toLowerCase().includes(q) || b.url.toLowerCase().includes(q) || b.tags.join(' ').toLowerCase().includes(q))
  );
  document.getElementById('bookmarksList').innerHTML = filtered.length
    ? filtered.map(b => `
      <div class="list-item">
        <div style="min-width:0">
          <div>
            <strong>${b.favorite ? '⭐ ' : ''}${esc(b.title)}</strong>
            <span class="badge">${esc(b.category)}</span>
            ${b.tags.map(t => `<span class="badge badge-ok">#${esc(t)}</span>`).join(' ')}
          </div>
          <div class="ltr muted">${esc(b.url)}</div>
          ${b.notes ? `<div class="muted">${esc(b.notes)}</div>` : ''}
        </div>
        <div class="row auto">
          <a class="btn btn-secondary btn-sm" href="${esc(b.url)}" target="_blank">فتح ↗</a>
          <button class="btn btn-secondary btn-sm" onclick="toggleBmFav('${b.id}')">⭐</button>
          <button class="btn btn-danger btn-sm" onclick="delBm('${b.id}')">🗑️</button>
        </div>
      </div>`).join('')
    : '<div class="muted">لا توجد روابط محفوظة بعد.</div>';
}

async function addBookmark() {
  const payload = {
    title: document.getElementById('bmTitle').value,
    url: document.getElementById('bmUrl').value,
    category: document.getElementById('bmCategory').value,
    tags: document.getElementById('bmTags').value,
    notes: document.getElementById('bmNotes').value,
  };
  if (!payload.url.trim()) return toast('أدخل الرابط أولاً');
  await api('/api/bookmarks', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(payload) });
  ['bmTitle', 'bmUrl', 'bmCategory', 'bmTags', 'bmNotes'].forEach(i => document.getElementById(i).value = '');
  toast('تم حفظ الرابط ✅');
  loadBookmarks();
}

async function toggleBmFav(id) { await api(`/api/bookmarks/${id}/favorite`, { method: 'POST' }); loadBookmarks(); }
async function delBm(id) {
  if (!(await uiConfirm('حذف هذا الرابط؟'))) return;
  await api(`/api/bookmarks/${id}`, { method: 'DELETE' });
  loadBookmarks();
}

function exportBookmarksJson() {
  const blob = new Blob([JSON.stringify(allBookmarks, null, 2)], { type: 'application/json' });
  const a = document.createElement('a');
  a.href = URL.createObjectURL(blob);
  a.download = 'baytak_bookmarks.json';
  a.click();
  URL.revokeObjectURL(a.href);
  toast('تم تصدير الروابط بنجاح ✅');
}

async function importBookmarksJson(inp) {
  if (!inp.files.length) return;
  try {
    const text = await inp.files[0].text();
    const items = JSON.parse(text);
    const r = await api('/api/bookmarks/import', {
      method: 'POST', headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ items: Array.isArray(items) ? items : [] })
    });
    inp.value = '';
    toast(`تم استيراد ${r.added || 0} رابط جديد ✅`);
    loadBookmarks();
  } catch {
    toast('ملف JSON غير صالح', 'error');
  }
}

// ===== 4. JOURNAL =====
let journalInitialized = false;
async function checkJournalStatus() {
  const st = await api('/api/journal/status');
  journalInitialized = st.initialized;
  if (st.unlocked) {
    document.getElementById('journalLockedCard').style.display = 'none';
    document.getElementById('journalUnlockedArea').style.display = 'block';
    loadJournalEntries();
  } else {
    document.getElementById('journalLockedCard').style.display = 'block';
    document.getElementById('journalUnlockedArea').style.display = 'none';
    document.getElementById('journalLockTitle').textContent = st.initialized ? 'خزنة اليوميات المشفرة (AES-256)' : 'إنشاء كلمة سر لخزنة اليوميات';
    document.getElementById('journalLockDesc').textContent = st.initialized ? 'أدخل كلمة السر لفتح يومياتك المشفرة محلياً.' : 'اختر كلمة سر قوية (4 أحرف+). لن تُحفظ كلمة السر أبداً وتُستخدم لاشتقاق مفتاح AES-256.';
    document.getElementById('journalAuthBtn').textContent = st.initialized ? 'فتح الخزنة' : 'تعيين كلمة السر وفتح الخزنة';
  }
}

async function submitJournalAuth() {
  const password = document.getElementById('journalPassword').value;
  const endpoint = journalInitialized ? '/api/journal/unlock' : '/api/journal/setup';
  const d = await api(endpoint, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ password }) });
  if (d.ok) {
    document.getElementById('journalPassword').value = '';
    toast('تم فتح الخزنة بنجاح 🔓');
    checkJournalStatus();
  } else {
    toast(d.error || 'خطأ');
  }
}

async function lockJournal() {
  await api('/api/journal/lock', { method: 'POST' });
  toast('تم قفل الخزنة ومسح المفتاح من الذاكرة 🔒');
  checkJournalStatus();
}

async function loadJournalEntries() {
  const d = await api('/api/journal/entries');
  if (!d.ok) return checkJournalStatus();
  document.getElementById('journalEntriesList').innerHTML = d.entries.length
    ? d.entries.map(e => {
        if (e.capsule_locked) {
          return `<div class="capsule-card">
            <div style="font-size:32px;margin-bottom:6px">⏳🔒</div>
            <strong style="font-size:15px">${esc(e.title)}</strong>
            <div class="muted mt-1">كبسولة وقت مشفّرة ومقفلة حتى تاريخ: <strong class="ltr">${esc(e.unlock_date)}</strong></div>
            <div class="mt-1"><button class="btn btn-danger btn-sm" onclick="delJournal('${e.id}')">حذف الكبسولة</button></div>
          </div>`;
        }
        return `<div class="card">
          <h3><span>${esc(e.mood)} ${esc(e.title)} ${e.unlock_date ? '<span class="badge badge-ok">⏳ فُتحت الكبسولة</span>' : ''}</span><div class="row auto"><span class="muted">${e.created_at}</span><button class="btn btn-danger btn-sm" onclick="delJournal('${e.id}')">حذف</button></div></h3>
          <div style="white-space:pre-wrap;line-height:1.7">${esc(e.content)}</div>
        </div>`;
      }).join('')
    : '<div class="muted">لا توجد تدوينات بعد. اكتب أول خاطرة أو كبسولة وقت لك!</div>';
}

async function addJournalEntry() {
  const payload = {
    title: document.getElementById('jTitle').value,
    mood: document.getElementById('jMood').value,
    content: document.getElementById('jContent').value,
    unlock_date: document.getElementById('jUnlockDate').value || '',
  };
  if (!payload.content.trim()) return toast('اكتب محتوى التدوينة أولاً');
  const d = await api('/api/journal/entries', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(payload) });
  if (d.ok) {
    document.getElementById('jTitle').value = '';
    document.getElementById('jContent').value = '';
    document.getElementById('jUnlockDate').value = '';
    toast(payload.unlock_date ? `تم قفل كبسولة الوقت حتى ${payload.unlock_date} ⏳` : 'تم الحفظ والتشفير بـ AES-256 ✅');
    loadJournalEntries();
  }
}

async function delJournal(id) {
  if (!(await uiConfirm('حذف هذه التدوينة نهائياً؟'))) return;
  await api('/api/journal/entries/' + id, { method: 'DELETE' });
  loadJournalEntries();
}

// ===== 5. PDF VAULT =====
async function loadPdfs() {
  allPdfs = await api('/api/pdfs');
  renderPdfs();
}

function fmtSize(b) {
  if (b >= 1073741824) return (b / 1073741824).toFixed(2) + ' GB';
  if (b >= 1048576) return (b / 1048576).toFixed(2) + ' MB';
  if (b >= 1024) return (b / 1024).toFixed(1) + ' KB';
  return b + ' B';
}

function renderPdfs() {
  const q = document.getElementById('pdfSearch').value.toLowerCase();
  const sortMode = document.getElementById('pdfSort')?.value || 'newest';
  const filtered = allPdfs.filter(d => !q || d.title.toLowerCase().includes(q) || d.category.toLowerCase().includes(q));
  if (sortMode === 'name') filtered.sort((a, b) => a.title.localeCompare(b.title));
  else if (sortMode === 'size') filtered.sort((a, b) => (b.size || 0) - (a.size || 0));
  const totalBytes = allPdfs.reduce((acc, d) => acc + (d.size || 0), 0);
  const badge = document.getElementById('pdfSummaryBadge');
  if (badge) badge.textContent = `${allPdfs.length} ملف · ${fmtSize(totalBytes)}`;
  document.getElementById('pdfList').innerHTML = filtered.length
    ? filtered.map(d => `
      <div class="list-item clickable" onclick="previewPdf('${d.id}','${esc(d.title)}')">
        <div style="min-width:0">
          <div style="font-weight:700;overflow:hidden;text-overflow:ellipsis;white-space:nowrap">📄 ${esc(d.title)}</div>
          <div class="muted">${esc(d.category)} · ${d.size_human}</div>
        </div>
        <button class="btn btn-danger btn-sm" onclick="event.stopPropagation();delPdf('${d.id}')">🗑️</button>
      </div>`).join('')
    : '<div class="muted">لا توجد ملفات PDF بعد. ارفع ملفاً أو الصق مساره.</div>';
}

function previewPdf(id, title) {
  activePdfId = id;
  document.getElementById('activePdfTitle').textContent = title;
  document.getElementById('pdfViewer').src = '/api/pdfs/' + id + '/view';
  document.getElementById('openPdfExtBtn').style.display = 'inline-flex';
}

async function uploadPdfFile() {
  const input = document.getElementById('pdfFileInput');
  if (!input.files.length) return;
  const fd = new FormData();
  fd.append('title', document.getElementById('pdfTitle').value);
  fd.append('category', document.getElementById('pdfCategory').value);
  fd.append('file', input.files[0]);
  const res = await fetch('/api/pdfs/upload', { method: 'POST', body: fd }).then(r => r.json());
  input.value = '';
  if (res.ok) { toast('تم رفع ملف PDF وحفظه ✅'); loadPdfs(); previewPdf(res.doc.id, res.doc.title); }
  else toast(res.error || 'فشل الرفع');
}

async function addLocalPdf() {
  const path = document.getElementById('pdfLocalPath').value.trim();
  if (!path) return;
  const res = await api('/api/pdfs/add-local', {
    method: 'POST', headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ path, title: document.getElementById('pdfTitle').value, category: document.getElementById('pdfCategory').value })
  });
  if (res.ok) { document.getElementById('pdfLocalPath').value = ''; toast('تمت إضافة الملف ✅'); loadPdfs(); previewPdf(res.doc.id, res.doc.title); }
  else toast(res.error || 'خطأ');
}

async function openPdfExternal() { if (activePdfId) await api('/api/pdfs/' + activePdfId + '/open', { method: 'POST' }); }
async function delPdf(id) {
  if (!confirm('حذف ملف PDF من المكتبة؟')) return;
  await api('/api/pdfs/' + id, { method: 'DELETE' });
  if (activePdfId === id) { document.getElementById('pdfViewer').src = 'about:blank'; activePdfId = null; }
  loadPdfs();
}

// ===== 6. APP LAUNCHER =====
async function searchLauncherTab() {
  const q = document.getElementById('launcherTabInput').value.trim();
  const apps = await api('/api/launcher/search?q=' + encodeURIComponent(q));
  document.getElementById('launcherTabResults').innerHTML = apps.map(a => `
    <div class="list-item clickable" onclick="launchApp('${esc(a.path.replace(/\\/g, '\\\\'))}')">
      <div style="min-width:0"><strong>🚀 ${esc(a.name)}</strong><div class="muted ltr" style="overflow:hidden;text-overflow:ellipsis;white-space:nowrap">${esc(a.path)}</div></div>
    </div>`).join('') || '<div class="muted">لا توجد تطبيقات مطابقة.</div>';
}

async function refreshLauncherApps() {
  const d = await api('/api/launcher/refresh', { method: 'POST' });
  toast(`تم تحديث القائمة (${d.count} تطبيق)`);
  searchLauncherTab();
}

async function launchApp(path) {
  await api('/api/launcher/launch', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ path }) });
  toast('جاري تشغيل التطبيق...');
  closeLauncherModal();
}

// Modal Ctrl+K
function openLauncherModal() {
  document.getElementById('launcherModal').classList.add('open');
  const inp = document.getElementById('modalSearchInput');
  inp.value = '';
  inp.focus();
  renderModalResults();
}
function closeLauncherModal() { document.getElementById('launcherModal').classList.remove('open'); }
async function renderModalResults() {
  const q = document.getElementById('modalSearchInput').value.trim().toLowerCase();
  const internal = TOOLS.filter(t => !q || t.title.toLowerCase().includes(q) || t.id.includes(q) || getToolText(t).title.toLowerCase().includes(q));
  const [apps, plugs] = await Promise.all([
    api('/api/launcher/search?q=' + encodeURIComponent(q)),
    api('/api/plugins').catch(() => [])
  ]);
  const plugHits = (plugs || []).filter(p => !q || p.name.toLowerCase().includes(q));
  document.getElementById('modalResults').innerHTML =
    internal.slice(0, 6).map(t => `<div class="list-item clickable" onclick="switchView('${t.id}');closeLauncherModal()"><div>${t.icon} <strong>${getToolText(t).title}</strong></div><span class="badge">${currentLang === 'en' ? 'Tool' : 'أداة داخلية'}</span></div>`).join('') +
    plugHits.slice(0, 6).map(p => `<div class="list-item clickable" onclick="runPluginItem('${p.id}');closeLauncherModal()"><div>${esc(p.icon)} <strong>${esc(p.name)}</strong></div><span class="badge badge-warn">Plugin</span></div>`).join('') +
    apps.slice(0, 10).map(a => `<div class="list-item clickable" onclick="launchApp('${esc(a.path.replace(/\\/g, '\\\\'))}')"><div>🚀 <strong>${esc(a.name)}</strong></div><span class="badge badge-ok">${currentLang === 'en' ? 'App' : 'تطبيق'}</span></div>`).join('');
}

document.addEventListener('keydown', e => {
  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') { e.preventDefault(); openLauncherModal(); }
  if (e.key === 'Escape') closeLauncherModal();
});

// ===== 7. SYSTEM MONITOR =====
async function loadMonitor() {
  const m = await api('/api/monitor');
  document.getElementById('monCpu').textContent = `${m.cpu_usage.toFixed(1)}%`;
  document.getElementById('monCpuBar').style.width = `${Math.min(100, m.cpu_usage)}%`;
  document.getElementById('monCpuName').textContent = `${m.cpu_cores} أنوية`;
  document.getElementById('monRam').textContent = `${m.ram_percent.toFixed(1)}%`;
  document.getElementById('monRamBar').style.width = `${Math.min(100, m.ram_percent)}%`;
  document.getElementById('monRamDetail').textContent = `${m.ram_used_gb.toFixed(1)} / ${m.ram_total_gb.toFixed(1)} GB`;
  document.getElementById('monGpuName').textContent = m.gpu.name;
  document.getElementById('monGpuVal').textContent = m.gpu.utilization != null ? `${m.gpu.utilization}%` : 'مدمج';

  const now = Date.now();
  if (lastRx !== null && lastNetTime !== null) {
    const dt = Math.max(0.5, (now - lastNetTime) / 1000);
    const rxRate = Math.max(0, (m.net_rx_bytes - lastRx) / dt / 1024).toFixed(1);
    const txRate = Math.max(0, (m.net_tx_bytes - lastTx) / dt / 1024).toFixed(1);
    document.getElementById('monNet').textContent = `↓ ${rxRate} | ↑ ${txRate} KB/s`;
  }
  lastRx = m.net_rx_bytes; lastTx = m.net_tx_bytes; lastNetTime = now;

  const hrs = Math.floor(m.uptime_secs / 3600);
  const mins = Math.floor((m.uptime_secs % 3600) / 60);
  document.getElementById('monUptime').textContent = `مدة التشغيل: ${hrs} س ${mins} د`;

  cpuHistory.push(m.cpu_usage); if (cpuHistory.length > 40) cpuHistory.shift();
  ramHistory.push(m.ram_percent); if (ramHistory.length > 40) ramHistory.shift();
  const toPts = arr => arr.map((v, i) => `${(i / 39) * 400},${115 - (Math.min(100, v) / 100) * 105}`).join(' ');
  document.getElementById('monSpark').innerHTML = `
    <polyline fill="none" stroke="#38bdf8" stroke-width="2.5" points="${toPts(cpuHistory)}"></polyline>
    <polyline fill="none" stroke="#818cf8" stroke-width="2.5" points="${toPts(ramHistory)}"></polyline>`;

  document.getElementById('monDisks').innerHTML = m.disks.map(d => `
    <div class="list-item" style="flex-direction:column;align-items:stretch;gap:6px">
      <div style="display:flex;justify-content:space-between"><strong>${esc(d.mount)} ${esc(d.name)}</strong><span>${d.used_gb.toFixed(0)} / ${d.total_gb.toFixed(0)} GB (${d.percent.toFixed(0)}%)</span></div>
      <div class="progress"><div class="progress-fill" style="width:${d.percent}%"></div></div>
    </div>`).join('');

  document.getElementById('monProcs').innerHTML = m.top_processes.map(p => `
    <tr><td>${esc(p.name)}</td><td class="ltr">${p.pid}</td><td>${p.cpu.toFixed(1)}%</td><td>${p.memory_mb.toFixed(0)} MB</td></tr>`).join('');
}

// ===== 8. CLEANER =====
async function scanCleaner() {
  toast('جاري فحص الملفات المؤقتة...');
  const r = await api('/api/cleaner/scan');
  document.getElementById('cleanTotalText').textContent = `${r.total_human} (${r.total_files} ملف)`;
  document.getElementById('cleanCategories').innerHTML = r.categories.map(c => `
    <label class="list-item" style="cursor:pointer">
      <div><input type="checkbox" class="clean-cat" value="${esc(c.name)}" checked style="width:auto;margin-left:8px" /><strong>${esc(c.name)}</strong><div class="muted">${c.count} ملف</div></div>
      <span class="badge badge-warn">${c.human}</span>
    </label>`).join('');
  document.getElementById('cleanItems').innerHTML = r.items.map(i => `
    <tr><td class="ltr" style="max-width:420px;overflow:hidden;text-overflow:ellipsis;white-space:nowrap">${esc(i.path)}</td><td>${esc(i.category)}</td><td>${i.size_human}</td></tr>`).join('');
  document.getElementById('runCleanBtn').disabled = r.total_files === 0;
}

async function runCleaner() {
  const categories = [...document.querySelectorAll('.clean-cat:checked')].map(el => el.value);
  if (!categories.length) return toast('اختر فئة واحدة على الأقل');
  if (!confirm('هل أنت متأكد من حذف الملفات المؤقتة المحددة؟')) return;
  const r = await api('/api/cleaner/clean', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ categories }) });
  toast(`تم حذف ${r.deleted_count} ملف وتوفير ${r.freed_human} (تخطى ${r.skipped_locked} مستخدم)`);
  scanCleaner();
}

// ===== 9. CONNECTIONS =====
async function loadConnections() {
  allConns = await api('/api/connections');
  renderConnections();
}
function renderConnections() {
  const q = document.getElementById('connSearch').value.toLowerCase();
  const f = document.getElementById('connFilter').value;
  const rows = allConns.filter(c => (f === 'ALL' || c.state === f) && (!q || c.process_name.toLowerCase().includes(q) || c.remote_addr.includes(q) || c.local_addr.includes(q)));
  document.getElementById('connBody').innerHTML = rows.slice(0, 200).map(c => `
    <tr>
      <td><strong>${esc(c.process_name)}</strong></td>
      <td class="ltr">${c.pid}</td>
      <td>${c.proto}</td>
      <td class="ltr">${esc(c.local_addr)}</td>
      <td class="ltr">${esc(c.remote_addr)}</td>
      <td><span class="badge ${c.state === 'ESTABLISHED' ? 'badge-ok' : ''}">${c.state}</span></td>
      <td>${c.pid > 4 ? `<button class="btn btn-danger btn-sm" onclick="killConnProc(${c.pid},'${esc(c.process_name)}')">إنهاء</button>` : '-'}</td>
    </tr>`).join('');
}
async function killConnProc(pid, name) {
  if (!confirm(`إنهاء البرنامج ${name} (PID ${pid})؟`)) return;
  const r = await api('/api/connections/kill', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ pid }) });
  toast(r.ok ? 'تم إنهاء العملية ✅' : (r.error || 'فشل'));
  loadConnections();
}

// ===== 10. FILE SERVER =====
async function loadFileServerStatus() {
  const s = await api('/api/fileserver/status');
  document.getElementById('fsStatusBox').innerHTML = s.running
    ? `<div class="list-item"><div><span class="badge badge-ok">يعمل الآن</span> <strong class="ltr">${esc(s.url)}</strong><div class="muted ltr">${esc(s.folder)}</div></div><a class="btn btn-secondary btn-sm" href="${esc(s.url)}" target="_blank">فتح ↗</a></div>`
    : '<div class="muted">السيرفر متوقف حالياً.</div>';
}
async function startFileServer() {
  const folder = document.getElementById('fsFolder').value.trim();
  const port = Number(document.getElementById('fsPort').value) || 8090;
  const r = await api('/api/fileserver/start', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ folder, port }) });
  toast(r.ok ? `تم تشغيل السيرفر على ${r.url}` : (r.error || 'خطأ'));
  loadFileServerStatus();
}
async function stopFileServer() { await api('/api/fileserver/stop', { method: 'POST' }); toast('تم إيقاف السيرفر'); loadFileServerStatus(); }

// ===== 11. SCAFFOLD =====
async function loadTemplates() {
  const list = await api('/api/scaffold/templates');
  document.getElementById('scaffoldTemplates').innerHTML = list.map(t => `
    <div class="list-item clickable" style="${selectedTemplate === t.id ? 'border-color:var(--accent)' : ''}" onclick="selectedTemplate='${t.id}';loadTemplates()">
      <div><strong>${esc(t.name)}</strong><div class="muted">${esc(t.description)}</div><div class="muted ltr mt-1">${t.files.join(' · ')}</div></div>
    </div>`).join('');
}
async function createScaffoldProject() {
  const payload = {
    template_id: selectedTemplate,
    project_name: document.getElementById('scafName').value.trim(),
    destination_dir: document.getElementById('scafDest').value.trim(),
  };
  const r = await api('/api/scaffold/create', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(payload) });
  if (r.ok) {
    document.getElementById('scafResult').innerHTML = `<div class="list-item"><span class="badge badge-ok">تم الإنشاء ✅</span><span class="ltr">${esc(r.path)}</span></div>`;
    toast('تم إنشاء المشروع وفتح المجلد ✅');
  } else toast(r.error || 'خطأ');
}

// ===== 12. P2P =====
async function loadP2P() {
  const d = await api('/api/p2p/status');
  document.getElementById('p2pLocalInfo').textContent = `${d.local_ip}:${d.p2p_port}`;
  document.getElementById('p2pRecvDir').textContent = d.received_dir;
  document.getElementById('p2pPeers').innerHTML = d.peers.length
    ? d.peers.map(p => `<div class="list-item clickable" onclick="document.getElementById('p2pTargetIp').value='${p.ip}';document.getElementById('p2pTargetPort').value='${p.p2p_port}'"><div><strong>💻 ${esc(p.name)}</strong><div class="muted ltr">${p.ip}:${p.p2p_port}</div></div><span class="badge badge-ok">متاح</span></div>`).join('')
    : '<div class="muted">لا يوجد أجهزة مكتشفة بعد (أدخل الـ IP يدوياً).</div>';
  document.getElementById('p2pTransfers').innerHTML = d.transfers.length
    ? d.transfers.map(t => `<div class="list-item"><div><strong>${t.direction === 'send' ? '⬆️' : '⬇️'} ${esc(t.filename)}</strong><div class="muted">${t.size_human} · ${t.peer} · ${t.time}</div></div><span class="badge">${t.status}</span></div>`).join('')
    : '<div class="muted">لا توجد عمليات نقل بعد.</div>';
}
async function sendP2PFile() {
  const payload = {
    target_ip: document.getElementById('p2pTargetIp').value.trim(),
    target_port: Number(document.getElementById('p2pTargetPort').value) || undefined,
    file_path: document.getElementById('p2pFilePath').value.trim(),
  };
  const r = await api('/api/p2p/send', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(payload) });
  toast(r.ok ? 'تم إرسال الملف بنجاح ✅' : (r.error || 'فشل الإرسال'));
  loadP2P();
}

// ===== 13. DOWNLOADER =====
async function loadDownloads() {
  const list = await api('/api/downloads');
  document.getElementById('dlList').innerHTML = list.length
    ? list.map(t => `
      <div class="list-item" style="flex-direction:column;align-items:stretch;gap:8px">
        <div style="display:flex;justify-content:space-between"><strong>⚡ ${esc(t.filename)}</strong><span class="badge">${t.status}</span></div>
        <div class="progress"><div class="progress-fill" style="width:${t.progress.toFixed(1)}%"></div></div>
        <div class="muted">${t.downloaded_human} / ${t.total_human} (${t.progress.toFixed(1)}%) · ${t.threads} خيوط</div>
      </div>`).join('')
    : '<div class="muted">لا توجد تحميلات بعد.</div>';
}
async function startDownload() {
  const url = document.getElementById('dlUrl').value.trim();
  const filename = document.getElementById('dlFilename').value.trim() || undefined;
  const threads = Number(document.getElementById('dlThreads').value) || 4;
  const r = await api('/api/downloads/start', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ url, filename, threads }) });
  toast(r.ok ? 'بدأ التحميل المتعدد الخيوط ⚡' : (r.error || 'خطأ'));
  loadDownloads();
}

// ===== 14. LAN CHAT =====
async function loadChat() {
  const d = await api('/api/chat/messages');
  if (!document.getElementById('chatNick').value) document.getElementById('chatNick').value = d.nickname;
  document.getElementById('chatNetBadge').textContent = `${d.local_ip}:${d.port}`;
  const box = document.getElementById('chatBox');
  box.innerHTML = d.messages.length
    ? d.messages.map(m => `<div class="chat-msg ${m.is_me ? 'me' : ''}"><div class="chat-meta">${esc(m.sender)} (${m.sender_ip}) · ${m.time}</div><div>${esc(m.text)}</div></div>`).join('')
    : '<div class="muted" style="text-align:center;margin:auto">لا توجد رسائل بعد. ابدأ المحادثة!</div>';
  box.scrollTop = box.scrollHeight;
}
async function sendChat() {
  const input = document.getElementById('chatInput');
  const text = input.value.trim();
  if (!text) return;
  const nickname = document.getElementById('chatNick').value.trim();
  await api('/api/chat/send', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ text, nickname }) });
  input.value = '';
  loadChat();
}

// ===== 15. SMART CLIPBOARD HISTORY =====
let clipFilter = 'all';
function setClipFilter(f, btn) {
  clipFilter = f;
  document.querySelectorAll('[data-cf]').forEach(b => b.classList.toggle('active', b === btn));
  loadClipboard();
}

function buildSmartClipActions(text, kind) {
  const t = text.trim();
  let extra = '';
  const enc = encodeURIComponent(t);
  if (kind === 'url') {
    extra += `<button class="btn btn-secondary btn-sm" onclick="showClipQr(decodeURIComponent('${enc}'))" title="توليد QR Code">QR</button>`;
  }
  const digits = t.replace(/[\s\-()]/g, '');
  if (/^\+?\d{9,15}$/.test(digits)) {
    const waNum = digits.replace(/^\+/, '');
    extra += `<a class="btn btn-success btn-sm" href="https://wa.me/${waNum}" target="_blank" title="فتح في واتساب">واتساب</a>`;
  }
  if (/^#[0-9a-fA-F]{6}$/.test(t)) {
    const r = parseInt(t.slice(1, 3), 16), g = parseInt(t.slice(3, 5), 16), b = parseInt(t.slice(5, 7), 16);
    extra += `<span class="badge"><i class="color-chip" style="background:${t}"></i>rgb(${r},${g},${b})</span>`;
  }
  return extra;
}

async function showClipQr(text) {
  const r = await api('/api/clipboard/qr', {
    method: 'POST', headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ text })
  });
  if (r.ok) {
    document.getElementById('qrModalSvg').innerHTML = r.svg;
    document.getElementById('qrModalText').textContent = text;
    document.getElementById('qrModal').classList.add('open');
  }
}

async function loadClipboard() {
  const q = document.getElementById('clipSearch').value.trim();
  const d = await api(`/api/clipboard?q=${encodeURIComponent(q)}&filter=${encodeURIComponent(clipFilter)}`);
  document.getElementById('clipCountBadge').textContent = `${d.count} عنصر`;
  document.getElementById('clipPauseBtn').textContent = d.paused ? '▶️ استئناف المراقبة' : '⏸️ إيقاف مؤقت';
  const kindBadge = k => k === 'url' ? '🔗 رابط' : k === 'code' ? '💻 كود' : '📝 نص';
  document.getElementById('clipboardList').innerHTML = d.items.length
    ? d.items.map(it => {
        const preview = esc(it.text.length > 220 ? it.text.slice(0, 220) + '...' : it.text);
        const encodedText = encodeURIComponent(it.text);
        const smartHtml = buildSmartClipActions(it.text, it.kind);
        const contentStyle = it.kind === 'code' ? 'font-family:Consolas,monospace;direction:ltr;text-align:left;background:rgba(0,0,0,0.22);padding:8px;border-radius:8px;' : '';
        return `<div class="list-item" style="align-items:flex-start">
          <div style="min-width:0;flex:1">
            <div style="margin-bottom:4px;display:flex;align-items:center;gap:6px;flex-wrap:wrap">
              ${it.pinned ? '<span class="badge badge-warn">📌 مثبت</span>' : ''}
              <span class="badge">${kindBadge(it.kind)}</span>
              ${it.label ? `<strong>${esc(it.label)}</strong>` : ''}
              <span class="muted">${it.created_at}</span>
            </div>
            <div style="white-space:pre-wrap;word-break:break-word;font-size:13px;color:var(--text);${contentStyle}">${preview}</div>
          </div>
          <div class="row auto" style="flex-wrap:wrap;justify-content:flex-end">
            ${smartHtml}
            <button class="btn btn-sm" onclick="copyClip(decodeURIComponent('${encodedText}'))">نسخ</button>
            <button class="btn btn-secondary btn-sm" onclick="toggleClipPin('${it.id}')">${it.pinned ? 'إلغاء' : '📌'}</button>
            <button class="btn btn-danger btn-sm" onclick="deleteClip('${it.id}')">🗑️</button>
          </div>
        </div>`;
      }).join('')
    : '<div class="muted">لا توجد عناصر مطابقة — انسخ أي نص أو رابط وسينحفظ تلقائياً هنا!</div>';
}

async function addPinnedClip() {
  const label = document.getElementById('clipManualLabel').value.trim();
  const text = document.getElementById('clipManualText').value;
  if (!text.trim()) return toast('اكتب النص أولاً');
  await api('/api/clipboard', {
    method: 'POST', headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ label, text, pinned: true })
  });
  document.getElementById('clipManualLabel').value = '';
  document.getElementById('clipManualText').value = '';
  toast('تم التثبيت بنجاح 📌');
  loadClipboard();
}

async function copyClip(text) {
  await api('/api/clipboard/copy', {
    method: 'POST', headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ text })
  });
  toast('تم النسخ إلى الحافظة ✅');
}

async function toggleClipPin(id) { await api(`/api/clipboard/${id}/pin`, { method: 'POST' }); loadClipboard(); }
async function deleteClip(id) { await api(`/api/clipboard/${id}`, { method: 'DELETE' }); loadClipboard(); }
async function toggleClipPause() { await api('/api/clipboard/pause', { method: 'POST' }); loadClipboard(); }
async function clearUnpinnedClips() {
  if (!(await uiConfirm('مسح جميع العناصر غير المثبتة؟'))) return;
  await api('/api/clipboard/clear', { method: 'POST' });
  toast('تم مسح العناصر غير المثبتة');
  loadClipboard();
}

// ===== 16. AIRDROP (PHONE <-> PC) =====
async function loadAirDrop() {
  const d = await api('/api/airdrop/status');
  document.getElementById('airdropQr').innerHTML = d.qr_svg || '';
  document.getElementById('airdropUrl').textContent = d.url;
  document.getElementById('airdropFolder').textContent = d.folder;
  document.getElementById('airdropFilesList').innerHTML = d.files.length
    ? d.files.map(f => {
        const enc = encodeURIComponent(f.name);
        const thumb = f.is_image
          ? `<img src="/api/airdrop/file/${enc}" style="width:52px;height:52px;border-radius:8px;object-fit:cover;flex-shrink:0" loading="lazy" />`
          : `<div style="width:52px;height:52px;border-radius:8px;background:var(--bg);display:grid;place-items:center;font-size:22px;flex-shrink:0">${f.is_video ? '🎬' : '📄'}</div>`;
        return `<div class="list-item">
          <div style="display:flex;align-items:center;gap:10px;min-width:0;flex:1">
            ${thumb}
            <div style="min-width:0">
              <div style="font-weight:700;overflow:hidden;text-overflow:ellipsis;white-space:nowrap">${esc(f.name)}</div>
              <div class="muted">${f.size_human} · ${f.modified}</div>
            </div>
          </div>
          <div class="row auto">
            <a class="btn btn-secondary btn-sm" href="/api/airdrop/dl/${enc}">⬇️ حفظ</a>
            <button class="btn btn-danger btn-sm" onclick="deleteAirDropFile(decodeURIComponent('${enc}'))">🗑️</button>
          </div>
        </div>`;
      }).join('')
    : '<div class="muted">لا توجد ملفات بعد. امسح الكود بجوالك وأرسل أول صورة أو فيديو!</div>';
}

async function uploadAirDropPc() {
  const input = document.getElementById('airdropPcInput');
  if (!input.files.length) return;
  const fd = new FormData();
  for (const f of input.files) fd.append('files', f);
  toast(`جاري مشاركة ${input.files.length} ملف مع الجوال...`);
  await fetch('/api/airdrop/upload', { method: 'POST', body: fd });
  input.value = '';
  toast('الملفات جاهزة للتحميل من أي جوال على الواي فاي ✅');
  loadAirDrop();
}

async function deleteAirDropFile(name) {
  await api('/api/airdrop/file/' + encodeURIComponent(name), { method: 'DELETE' });
  loadAirDrop();
}

async function openAirDropFolder() {
  await api('/api/airdrop/open-folder', { method: 'POST' });
}

// ===== 17. SMART REMINDERS =====
async function loadReminders() {
  const s = await api('/api/reminders');
  document.getElementById('tgToken').value = s.telegram?.bot_token || '';
  document.getElementById('tgChatId').value = s.telegram?.chat_id || '';
  const repLabel = r => r === 'daily' ? 'يومياً' : r === 'weekly' ? 'أسبوعياً' : 'مرة واحدة';
  document.getElementById('remindersList').innerHTML = s.reminders.length
    ? s.reminders.map(r => `
      <div class="list-item" style="opacity:${r.enabled ? '1' : '0.55'}">
        <div style="min-width:0;flex:1">
          <div>
            <strong>${esc(r.title)}</strong>
            <span class="badge">${esc(r.category)}</span>
            <span class="badge badge-ok ltr">${r.time}</span>
            <span class="muted">${repLabel(r.repeat)}</span>
          </div>
          ${r.message ? `<div class="muted">${esc(r.message)}</div>` : ''}
          <div class="muted" style="font-size:11px;margin-top:3px">
            ${r.notify_desktop ? '🖥️ سطح مكتب' : ''} ${r.notify_telegram ? ' · 🤖 تيليجرام' : ''}
          </div>
        </div>
        <div class="row auto">
          <button class="btn btn-secondary btn-sm" onclick="toggleReminder('${r.id}')">${r.enabled ? 'إيقاف' : 'تفعيل'}</button>
          <button class="btn btn-danger btn-sm" onclick="deleteReminder('${r.id}')">🗑️</button>
        </div>
      </div>`).join('')
    : '<div class="muted">لا توجد تنبيهات مجدولة بعد. أضف أول موعد أو دواء أو فاتورة!</div>';
}

async function addReminder() {
  const payload = {
    title: document.getElementById('remTitle').value.trim(),
    message: document.getElementById('remMessage').value.trim(),
    category: document.getElementById('remCategory').value,
    time: document.getElementById('remTime').value,
    date: document.getElementById('remDate').value,
    repeat: document.getElementById('remRepeat').value,
    notify_desktop: document.getElementById('remDesk').checked,
    notify_telegram: document.getElementById('remTg').checked,
  };
  if (!payload.title || !payload.time) return toast('أدخل عنوان التنبيه والوقت أولاً');
  const r = await api('/api/reminders', {
    method: 'POST', headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(payload)
  });
  if (r.ok) {
    document.getElementById('remTitle').value = '';
    document.getElementById('remMessage').value = '';
    toast('تم جدولة التنبيه بنجاح 🔔');
    loadReminders();
  } else toast(r.error || 'خطأ');
}

async function toggleReminder(id) { await api(`/api/reminders/${id}/toggle`, { method: 'POST' }); loadReminders(); }
async function deleteReminder(id) { await api(`/api/reminders/${id}`, { method: 'DELETE' }); loadReminders(); }

async function saveTelegramCfg() {
  const bot_token = document.getElementById('tgToken').value.trim();
  const chat_id = document.getElementById('tgChatId').value.trim();
  await api('/api/reminders/telegram', {
    method: 'POST', headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ bot_token, chat_id })
  });
  toast('تم حفظ إعدادات بوت تيليجرام ✅');
}

async function testReminderAlert() {
  const r = await api('/api/reminders/test', { method: 'POST' });
  if (r.ok) toast(r.telegram === 'sent' ? 'تم إرسال تنبيه لسطح المكتب وتيليجرام ✅' : 'تم إرسال تنبيه سطح المكتب (تيليجرام غير مربوط)');
  else toast('خطأ في تيليجرام: ' + (r.error || ''));
}

// ===== 20. AUTO-UPDATER =====
async function loadUpdaterInfo() {
  const d = await api('/api/updater/info');
  document.getElementById('updCurrentVer').textContent = 'v' + d.current_version;
  document.getElementById('updDataDir').textContent = d.data_dir;
  document.getElementById('updExePath').textContent = d.exe_path;
  document.getElementById('updUrl').value = d.config?.update_url || '';
  document.getElementById('updLastCheck').textContent = d.config?.last_check
    ? `آخر فحص: ${d.config.last_check}`
    : 'آخر فحص: لم يتم الفحص بعد';
}

async function saveUpdaterUrl() {
  const update_url = document.getElementById('updUrl').value.trim();
  await api('/api/updater/config', {
    method: 'POST', headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ update_url })
  });
  toast('تم حفظ رابط التحديثات ✅');
}

async function checkForUpdates() {
  await saveUpdaterUrl();
  const box = document.getElementById('updResultBox');
  box.innerHTML = '<div class="muted">جاري فحص التحديثات...</div>';
  const r = await api('/api/updater/check', { method: 'POST' });
  if (!r.ok) {
    box.innerHTML = `<div class="list-item"><span class="badge badge-danger">تنبيه</span><span>${esc(r.error)}</span></div>`;
    return;
  }
  if (r.has_update) {
    box.innerHTML = `<div class="card" style="border-color:var(--success)">
      <h3>🎉 يتوفر تحديث جديد: <span class="ltr">v${esc(r.latest_version)}</span></h3>
      ${r.notes ? `<div class="muted mb-2" style="white-space:pre-wrap">${esc(r.notes)}</div>` : ''}
      ${r.download_url ? `<button class="btn btn-success" onclick="installUpdateNow('${esc(r.download_url)}')">⬇️ تحميل وتشغيل التحديث الآن</button>` : '<div class="muted">لا يوجد ملف .exe مرفق في هذا الإصدار.</div>'}
    </div>`;
  } else {
    box.innerHTML = `<div class="list-item"><span class="badge badge-ok">محدّث ✅</span><span>أنت تستخدم أحدث إصدار (v${esc(r.current_version)})</span></div>`;
  }
  loadUpdaterInfo();
}

async function installUpdateNow(download_url) {
  toast('جاري تحميل التحديث وتشغيل المثبت...');
  const r = await api('/api/updater/install', {
    method: 'POST', headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ download_url })
  });
  if (r.ok) {
    toast('تم فتح المثبت الجديد! سيتم إغلاق النسخة الحالية...');
    setTimeout(() => fetch('/api/shutdown', { method: 'POST' }), 1200);
  } else toast(r.error || 'فشل التحديث');
}

async function openAppDataFolder() {
  await api('/api/updater/open-data', { method: 'POST' });
}

// ===== 27. ENCRYPTED BACKUP & MEDIA CLEANUP =====
async function loadBackups() {
  const r = await api('/api/backup/list');
  const box = document.getElementById('backupsList');
  if (!box) return;
  box.innerHTML = (r.files && r.files.length)
    ? r.files.map(f => `
      <div class="list-item">
        <div style="min-width:0"><strong>💾 ${esc(f.name)}</strong><div class="muted">${f.size_human} · ${f.modified}</div></div>
        <button class="btn btn-secondary btn-sm auto" onclick="document.getElementById('restorePath').value='${esc(f.path.replace(/\\/g, '\\\\'))}'">اختيار للاسترجاع</button>
      </div>`).join('')
    : '<div class="muted">لا توجد نسخ احتياطية مشفرة بعد.</div>';
}

async function createEncryptedBackup() {
  const password = document.getElementById('backupPass').value;
  if (password.length < 4) return toast('أدخل كلمة سر (4 أحرف على الأقل)', 'warning');
  toast('جاري إنشاء النسخة المشفرة...');
  const r = await api('/api/backup/create', {
    method: 'POST', headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ password })
  });
  if (r.ok) {
    toast(`تم إنشاء النسخة (${r.file_count} ملف · ${r.size_human}) ✅`);
    document.getElementById('backupPass').value = '';
    loadBackups();
  } else toast(r.error || 'فشل النسخ الاحتياطي', 'error');
}

async function restoreEncryptedBackup() {
  const password = document.getElementById('backupPass').value;
  const backup_path = document.getElementById('restorePath').value.trim();
  if (!backup_path || !password) return toast('أدخل مسار النسخة وكلمة السر', 'warning');
  if (!(await uiConfirm('استرجاع النسخة الاحتياطية فوق البيانات الحالية؟'))) return;
  const r = await api('/api/backup/restore', {
    method: 'POST', headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ password, backup_path })
  });
  if (r.ok) toast(`تم استرجاع ${r.restored_files} ملف بنجاح ✅ — أعد فتح التبويب لرؤية البيانات.`);
  else toast(r.error || 'فشل الاسترجاع', 'error');
}

async function openBackupsFolder() {
  await api('/api/backup/open-folder', { method: 'POST' });
}

async function runOldMediaCleanup() {
  const days = Number(document.getElementById('cleanupDays').value) || 7;
  if (!(await uiConfirm(`حذف ملفات AirDrop والانتركم الأقدم من ${days} يوم؟`))) return;
  const r = await api('/api/backup/cleanup', {
    method: 'POST', headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ days, target: 'all' })
  });
  toast(`تم حذف ${r.removed} ملف وتوفير ${r.freed_human} ✅`);
}

// ===== 21. PRIVACY SHIELD =====
async function scanDuplicates() {
  const folder = document.getElementById('dupFolder').value.trim();
  if (!folder) return toast('أدخل مسار المجلد أولاً');
  document.getElementById('dupSummaryBadge').textContent = 'جاري الفحص...';
  const r = await api('/api/privacy/duplicates', {
    method: 'POST', headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ folder })
  });
  if (!r.ok) { toast(r.error || 'خطأ'); return; }
  document.getElementById('dupSummaryBadge').textContent = `${r.group_count} مجموعة · مهدر: ${r.total_wasted_human}`;
  document.getElementById('dupList').innerHTML = r.groups.length
    ? r.groups.map(g => `
      <div class="card" style="padding:12px">
        <div style="display:flex;justify-content:space-between;margin-bottom:6px">
          <strong>${g.files.length} نسخ متطابقة (${g.size_human})</strong>
          <span class="badge badge-warn">مهدر: ${g.wasted_human}</span>
        </div>
        ${g.files.map((fp, i) => `
          <div class="list-item" style="padding:6px 10px;margin-top:4px">
            <span class="ltr" style="font-size:12px;word-break:break-all">${esc(fp)}</span>
            ${i > 0 ? `<button class="btn btn-danger btn-sm auto" onclick="deleteDupFile('${esc(fp.replace(/\\/g,'\\\\'))}')">حذف المكرر</button>` : '<span class="badge badge-ok auto">الأصل</span>'}
          </div>`).join('')}
      </div>`).join('')
    : '<div class="muted">لا توجد ملفات مكررة في هذا المجلد! ✅</div>';
}

async function deleteDupFile(path) {
  if (!confirm('حذف النسخة المكررة؟\n' + path)) return;
  const r = await api('/api/privacy/duplicates/delete', {
    method: 'POST', headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ paths: [path] })
  });
  toast(`تم حذف ${r.deleted} ملف وتوفير ${r.freed_human}`);
  scanDuplicates();
}

async function calcFileHash() {
  const path = document.getElementById('hashFilePath').value.trim();
  if (!path) return;
  const r = await api('/api/privacy/hash', {
    method: 'POST', headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ path })
  });
  document.getElementById('hashResult').textContent = r.ok
    ? `SHA-256 (${r.size_human}):\n${r.sha256}`
    : (r.error || 'خطأ');
}

async function shredSensitiveFile() {
  const path = document.getElementById('shredFilePath').value.trim();
  if (!path) return;
  if (!confirm('تحذير: سيتم طمس محتوى الملف وحذفه نهائياً بدون أي إمكانية للاسترجاع! متابعة؟')) return;
  const r = await api('/api/privacy/shred', {
    method: 'POST', headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ path })
  });
  document.getElementById('shredResult').textContent = r.ok ? `تم الحذف الآمن النهائي (${r.shredded_human}) ✅` : (r.error || 'فشل');
}

// ===== 22. BATCH IMAGE TOOLS =====
async function runImageBatch() {
  const inp = document.getElementById('imgBatchInput');
  if (!inp.files.length) return;
  const fd = new FormData();
  fd.append('format', document.getElementById('imgFormat').value);
  fd.append('quality', document.getElementById('imgQuality').value);
  fd.append('max_width', document.getElementById('imgMaxW').value);
  for (const f of inp.files) fd.append('files', f);
  document.getElementById('imgSummaryBadge').textContent = `جاري معالجة ${inp.files.length} صورة...`;
  const r = await fetch('/api/images/process', { method: 'POST', body: fd }).then(x => x.json());
  inp.value = '';
  if (!r.ok) { toast(r.error || 'فشل'); return; }
  document.getElementById('imgSummaryBadge').textContent = `${r.count} صورة · ${r.total_in_human} ← ${r.total_out_human} (توفير ${r.total_saved_percent.toFixed(0)}%)`;
  document.getElementById('imgResultsList').innerHTML = r.items.map(it => `
    <div class="list-item">
      <div><strong>${esc(it.original_name)}</strong> → <span class="badge">${esc(it.output_name)}</span></div>
      <div class="muted">${it.original_human} → <strong>${it.output_human}</strong> (${it.saved_percent.toFixed(0)}%) · EXIF محذوف ✅</div>
    </div>`).join('');
  toast('تمت معالجة الصور ومسح EXIF بنجاح ✅');
}

async function openImgOutFolder() {
  await api('/api/images/open-folder', { method: 'POST' });
}

// ===== 23. NETWORK ANALYZER =====
async function scanLanDevices() {
  const body = document.getElementById('lanDevicesBody');
  body.innerHTML = '<tr><td colspan="3" class="muted">جاري فحص الشبكة...</td></tr>';
  const r = await api('/api/net/scan');
  body.innerHTML = r.devices.length
    ? r.devices.map(d => `<tr><td class="ltr"><strong>${esc(d.ip)}</strong></td><td class="ltr">${esc(d.mac)}</td><td><span class="badge">${esc(d.kind)}</span></td></tr>`).join('')
    : '<tr><td colspan="3" class="muted">لم يتم العثور على أجهزة بعد.</td></tr>';
}

async function runPingTest() {
  const host = document.getElementById('pingCustomHost').value.trim();
  const box = document.getElementById('pingResultsList');
  box.innerHTML = '<div class="muted">جاري القياس...</div>';
  const r = await api('/api/net/ping', {
    method: 'POST', headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ host: host || null })
  });
  box.innerHTML = r.results.map(x => `
    <div class="list-item">
      <div><strong>${esc(x.label)}</strong> <span class="muted ltr">(${esc(x.host)})</span></div>
      <div><strong>${x.avg_ms != null ? x.avg_ms + ' ms' : '--'}</strong> <span class="badge">${esc(x.status)}</span></div>
    </div>`).join('');
}

// ===== 24. DIAGNOSTICS & 25. SECOND SCREEN =====
async function loadDiagnostics() {
  const d = await api('/api/monitor/diagnostics');
  document.getElementById('diagPeakCpu').textContent = `${d.peak_cpu.toFixed(0)}%`;
  document.getElementById('diagAvgCpu').textContent = `${d.avg_cpu.toFixed(0)}%`;
  document.getElementById('diagPeakRam').textContent = `${d.peak_ram.toFixed(0)}%`;
  document.getElementById('diagTopProc').textContent = `${d.top_proc} (${d.top_proc_mb.toFixed(0)} MB)`;
  document.getElementById('diagAlerts').innerHTML = d.alerts.map(a => `<div class="list-item">${esc(a)}</div>`).join('');
}

async function pushSecondScreen() {
  const title = document.getElementById('s2PcTitle').value.trim() || 'ملاحظة من الكمبيوتر';
  const note_text = document.getElementById('s2PcNote').value;
  await api('/api/screen2/state', {
    method: 'POST', headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ title, note_text })
  });
  toast('تم الإرسال إلى الشاشة الثانية في جوالك 🪞✅');
}

// Sync Pomodoro timer gently to Second Screen
setInterval(() => {
  const pomo_display = document.getElementById('pomoDisplay')?.textContent || '25:00';
  const pomo_mode = document.getElementById('pomoModeText')?.textContent || 'جاهز';
  fetch('/api/screen2/state', {
    method: 'POST', headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ pomo_display, pomo_mode })
  }).catch(() => {});
}, 4000);

// ===== 26. PASSWORD & 2FA/TOTP VAULT =====
let vaultInitialized = false;
let allVaultItems = [];

async function checkVaultStatus() {
  const st = await api('/api/vault/status');
  vaultInitialized = st.initialized;
  if (st.unlocked) {
    document.getElementById('vaultLockedCard').style.display = 'none';
    document.getElementById('vaultUnlockedArea').style.display = 'block';
    loadVaultItems();
  } else {
    document.getElementById('vaultLockedCard').style.display = 'block';
    document.getElementById('vaultUnlockedArea').style.display = 'none';
    document.getElementById('vaultLockTitle').textContent = st.initialized
      ? 'خزنة كلمات المرور و 2FA (AES-256)'
      : 'إنشاء كلمة سر رئيسية لخزنة كلمات المرور';
    document.getElementById('vaultAuthBtn').textContent = st.initialized
      ? 'فتح الخزنة'
      : 'تعيين كلمة السر الرئيسية';
  }
}

async function submitVaultAuth() {
  const password = document.getElementById('vaultPassword').value;
  const endpoint = vaultInitialized ? '/api/vault/unlock' : '/api/vault/setup';
  const r = await api(endpoint, {
    method: 'POST', headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ password })
  });
  if (r.ok) {
    document.getElementById('vaultPassword').value = '';
    toast('تم فتح خزنة كلمات المرور 🔓');
    checkVaultStatus();
  } else toast(r.error || 'خطأ');
}

async function lockVault() {
  await api('/api/vault/lock', { method: 'POST' });
  allVaultItems = [];
  toast('تم قفل الخزنة ومسح المفتاح من الذاكرة 🔒');
  checkVaultStatus();
}

async function genVaultPassword() {
  const r = await api('/api/vault/generate', {
    method: 'POST', headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ length: 20, symbols: true })
  });
  if (r.ok) {
    document.getElementById('vPass').value = r.password;
    toast('تم توليد كلمة مرور قوية 🎲');
  }
}

async function addVaultItem() {
  const payload = {
    site: document.getElementById('vSite').value.trim(),
    username: document.getElementById('vUser').value.trim(),
    password: document.getElementById('vPass').value,
    totp_secret: document.getElementById('vTotp').value.trim(),
    notes: document.getElementById('vNotes').value.trim(),
  };
  if (!payload.site || !payload.password) return toast('أدخل اسم الموقع وكلمة المرور');
  const r = await api('/api/vault/items', {
    method: 'POST', headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(payload)
  });
  if (r.ok) {
    ['vSite', 'vUser', 'vPass', 'vTotp', 'vNotes'].forEach(i => document.getElementById(i).value = '');
    toast('تم حفظ الحساب مشفراً بـ AES-256 ✅');
    loadVaultItems();
  } else toast(r.error || 'خطأ');
}

async function loadVaultItems() {
  const r = await api('/api/vault/items');
  if (!r.ok) return checkVaultStatus();
  allVaultItems = r.items || [];
  renderVaultItems();
}

function renderVaultItems() {
  const q = (document.getElementById('vaultSearch')?.value || '').toLowerCase();
  const filtered = allVaultItems.filter(it =>
    !q || it.site.toLowerCase().includes(q) || it.username.toLowerCase().includes(q)
  );
  document.getElementById('vaultCountBadge').textContent = `${filtered.length} حساب`;
  document.getElementById('vaultItemsList').innerHTML = filtered.length
    ? filtered.map(it => {
        const encPass = encodeURIComponent(it.password);
        const encUser = encodeURIComponent(it.username);
        const totpHtml = it.has_totp && it.totp_code
          ? `<button class="totp-pill" onclick="copyVaultSecret(decodeURIComponent('${it.totp_code}'))" title="انقر لنسخ رمز 2FA">${it.totp_code} <small style="font-size:10px;opacity:0.7">(${it.totp_remaining}s)</small></button>`
          : '';
        return `<div class="list-item">
          <div style="min-width:0;flex:1">
            <div style="display:flex;align-items:center;gap:8px;flex-wrap:wrap">
              <strong>🔐 ${esc(it.site)}</strong>
              <span class="muted ltr">${esc(it.username)}</span>
              ${totpHtml}
            </div>
            ${it.notes ? `<div class="muted">${esc(it.notes)}</div>` : ''}
          </div>
          <div class="row auto">
            <button class="btn btn-secondary btn-sm" onclick="copyVaultSecret(decodeURIComponent('${encUser}'))">نسخ المستخدم</button>
            <button class="btn btn-sm" onclick="copyVaultSecret(decodeURIComponent('${encPass}'))">نسخ الباسورد</button>
            <button class="btn btn-danger btn-sm" onclick="deleteVaultItem('${it.id}')">🗑️</button>
          </div>
        </div>`;
      }).join('')
    : '<div class="muted">لا توجد حسابات محفوظة بعد.</div>';
}

async function copyVaultSecret(text) {
  const r = await api('/api/vault/copy-secret', {
    method: 'POST', headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ text, clear_after_secs: 20 })
  });
  if (r.ok) toast('تم النسخ ✅ (سيُمسح تلقائياً من الحافظة بعد 20 ثانية)');
}

async function deleteVaultItem(id) {
  if (!(await uiConfirm('حذف هذا الحساب من الخزنة نهائياً؟'))) return;
  await api('/api/vault/items/' + id, { method: 'DELETE' });
  loadVaultItems();
}

// ===== 28. PLUGINS / CUSTOM ACTIONS =====
async function loadPlugins() {
  const list = await api('/api/plugins').catch(() => []);
  const box = document.getElementById('pluginsList');
  if (!box) return;
  box.innerHTML = list.length
    ? list.map(p => `
      <div class="list-item">
        <div style="min-width:0;flex:1">
          <strong>${esc(p.icon)} ${esc(p.name)}</strong> <span class="badge">${esc(p.kind)}</span>
          <div class="muted ltr" style="font-size:11.5px;overflow:hidden;text-overflow:ellipsis;white-space:nowrap">${esc(p.target)}</div>
        </div>
        <div class="row auto">
          <button class="btn btn-sm" onclick="runPluginItem('${p.id}')">▶️</button>
          <button class="btn btn-danger btn-sm" onclick="deletePluginItem('${p.id}')">🗑️</button>
        </div>
      </div>`).join('')
    : '<div class="muted">لا توجد إضافات بعد.</div>';
}

async function addPluginItem() {
  const payload = {
    icon: document.getElementById('plIcon').value.trim() || '🧩',
    name: document.getElementById('plName').value.trim(),
    kind: document.getElementById('plKind').value,
    target: document.getElementById('plTarget').value.trim(),
  };
  if (!payload.name || !payload.target) return toast('أدخل الاسم والأمر/الرابط', 'warning');
  const r = await api('/api/plugins', {
    method: 'POST', headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(payload)
  });
  if (r.ok) {
    document.getElementById('plName').value = '';
    document.getElementById('plTarget').value = '';
    toast('تمت الإضافة — ظهرت الآن في Ctrl+K و Stream Deck ✅');
    loadPlugins();
  }
}

async function runPluginItem(id) {
  const r = await api(`/api/plugins/${id}/run`, { method: 'POST' });
  toast(r.ok ? 'تم تشغيل الإضافة ✅' : (r.error || 'فشل'));
}

async function deletePluginItem(id) {
  await api(`/api/plugins/${id}`, { method: 'DELETE' });
  loadPlugins();
}

async function openPluginsJson() {
  await api('/api/plugins/open-file', { method: 'POST' });
}

// ===== 29. LOCAL OCR (WINDOWS WINRT OCR) =====
async function runLocalOcr() {
  const inp = document.getElementById('ocrInput');
  if (!inp.files.length) return;
  const fd = new FormData();
  fd.append('lang', document.getElementById('ocrLang').value);
  fd.append('file', inp.files[0]);
  document.getElementById('ocrResult').value = 'جاري استخراج النص محلياً...';
  const r = await fetch('/api/ocr/extract', { method: 'POST', body: fd }).then(x => x.json());
  inp.value = '';
  if (r.ok) {
    document.getElementById('ocrResult').value = r.text || '(لم يتم العثور على نص واضح)';
    toast('تم استخراج النص من الصورة ✅');
  } else {
    document.getElementById('ocrResult').value = '';
    toast(r.error || 'فشل استخراج النص', 'error');
  }
}

async function copyOcrText() {
  const text = document.getElementById('ocrResult').value;
  if (!text.trim()) return;
  await copyClip(text);
}

// Smart periodic live refresh (pauses automatically when window is hidden/minimized -> near-zero CPU!)
setInterval(() => {
  if (document.visibilityState === 'hidden') return;
  if (currentView === 'monitor') loadMonitor();
  if (currentView === 'downloader') loadDownloads();
  if (currentView === 'lanchat') loadChat();
  if (currentView === 'p2p') loadP2P();
  if (currentView === 'clipboard') loadClipboard();
  if (currentView === 'airdrop') loadAirDrop();
  if (currentView === 'vault' && allVaultItems.length) loadVaultItems();
}, 2500);

// Initial load
loadHome();
renderMdPreview();

// ===== SIDEBAR COLLAPSE =====
function toggleSidebar() {
  const sb = document.getElementById('sidebar');
  sb.classList.toggle('collapsed');
  localStorage.setItem('baytak_sb_collapsed', sb.classList.contains('collapsed') ? '1' : '0');
}
if (localStorage.getItem('baytak_sb_collapsed') === '1') {
  document.getElementById('sidebar')?.classList.add('collapsed');
}

// ===== GREETING & LIVE CLOCK =====
function updateGreetingClock() {
  const now = new Date();
  const h = now.getHours();
  const isEn = currentLang === 'en';
  const greet = isEn
    ? (h < 12 ? `${I18N_EN.greet[0]} ☀️` : h < 18 ? `${I18N_EN.greet[1]} 🌤️` : `${I18N_EN.greet[2]} 🌙`)
    : (h < 12 ? 'صباح الخير ☀️' : h < 18 ? 'طاب يومك 🌤️' : 'مساء الخير 🌙');
  const locale = isEn ? 'en-US' : 'ar-SA';
  const timeStr = now.toLocaleTimeString(locale, { hour: '2-digit', minute: '2-digit' });
  const dateStr = now.toLocaleDateString(locale, { weekday: 'short', month: 'short', day: 'numeric' });
  const el = document.getElementById('greetingClock');
  if (el) el.textContent = `${greet} · ${dateStr} · ${timeStr}`;
}
updateGreetingClock();
setInterval(updateGreetingClock, 15000);
applyLanguage();

// ===== FIRST-RUN ONBOARDING GUIDE =====
function openOnboarding() {
  document.getElementById('onboardingModal')?.classList.add('open');
}
function closeOnboarding() {
  document.getElementById('onboardingModal')?.classList.remove('open');
  localStorage.setItem('baytak_onboarded_v41', '1');
}
if (!localStorage.getItem('baytak_onboarded_v41')) {
  setTimeout(openOnboarding, 350);
}

// ===== SILENT AUTO-UPDATE CHECK ON STARTUP =====
async function silentStartupUpdateCheck() {
  try {
    const r = await fetch('/api/updater/check', { method: 'POST' }).then(x => x.json());
    if (r && r.ok && r.has_update) {
      const pill = document.getElementById('topUpdatePill');
      if (pill) {
        pill.textContent = `🎉 تحديث جديد v${r.latest_version}`;
        pill.classList.add('show');
      }
      toast(`🎉 يتوفر تحديث جديد (v${r.latest_version}) — اضغط الشريط الأخضر بالأعلى!`);
    }
  } catch {}
}
setTimeout(silentStartupUpdateCheck, 2200);
