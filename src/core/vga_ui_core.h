/* Shared Adwaita Desktop UI & Anti-Aliased Software Canvas Core (Windows & Linux) */
#ifndef VGA_UI_CORE_H
#define VGA_UI_CORE_H

#ifndef vga_modal_active
#define vga_modal_active() (g_show_settings || g_show_help || g_show_prompt_menu || g_show_export_menu || g_show_onboarding || g_show_onb_lang_menu)
#endif

static inline uint32_t rgb(int r, int g, int b) {
    if (r < 0) r = 0; else if (r > 255) r = 255;
    if (g < 0) g = 0; else if (g > 255) g = 255;
    if (b < 0) b = 0; else if (b > 255) b = 255;
    return ((uint32_t)r) | ((uint32_t)g << 8) | ((uint32_t)b << 16);
}

static uint32_t blend_rgb(uint32_t c1, uint32_t c2, double t) {
    if (t < 0.0) t = 0.0; else if (t > 1.0) t = 1.0;
    int r1 = (int)(c1 & 0xFF), g1 = (int)((c1 >> 8) & 0xFF), b1 = (int)((c1 >> 16) & 0xFF);
    int r2 = (int)(c2 & 0xFF), g2 = (int)((c2 >> 8) & 0xFF), b2 = (int)((c2 >> 16) & 0xFF);
    return rgb((int)(r1 + (r2 - r1) * t + 0.5),
               (int)(g1 + (g2 - g1) * t + 0.5),
               (int)(b1 + (b2 - b1) * t + 0.5));
}


/* -------------------------------------------------------------------------
   Adwaita Dark / Light Design System & GDI Primitives
   ------------------------------------------------------------------------- */
typedef struct {
    uint32_t win_bg;
    uint32_t header_bg;
    uint32_t header_line;
    uint32_t card_bg;
    uint32_t card_border;
    uint32_t sum_bg;
    uint32_t sum_border;
    uint32_t chart_bg;
    uint32_t grid;
    uint32_t primary_bg;
    uint32_t primary_hov;
    uint32_t sec_bg;
    uint32_t sec_hov;
    uint32_t tab_act;
    uint32_t text;
    uint32_t muted;
    uint32_t female;
    uint32_t female_glow;
    uint32_t female_bg;
    uint32_t male;
    uint32_t male_glow;
    uint32_t male_bg;
    uint32_t iris_glow;
    uint32_t overlap;
    uint32_t overlap_bg;
    uint32_t purple_bg;
    uint32_t purple_txt;
    uint32_t mint;
    uint32_t green;
    uint32_t green_bg;
    uint32_t coral;
    uint32_t coral_bg;
    uint32_t needle;
} ThemePal;

static ThemePal get_theme_pal(void) {
    ThemePal p;
    int dark = (strcmp(g_theme, "dark") == 0);
    if (dark) {
        p.win_bg      = rgb(13, 15, 23);
        p.header_bg   = rgb(19, 22, 33);
        p.header_line = rgb(43, 50, 70);
        p.card_bg     = rgb(25, 29, 43);
        p.card_border = rgb(52, 60, 84);
        p.sum_bg      = rgb(28, 32, 54);
        p.sum_border  = rgb(98, 96, 186);
        p.chart_bg    = rgb(16, 19, 29);
        p.grid        = rgb(44, 52, 72);
        p.primary_bg  = rgb(99, 102, 241);
        p.primary_hov = rgb(121, 124, 252);
        p.sec_bg      = rgb(38, 44, 62);
        p.sec_hov     = rgb(54, 61, 84);
        p.tab_act     = rgb(43, 50, 72);
        p.text        = rgb(242, 245, 252);
        p.muted       = rgb(160, 170, 194);
        p.female      = rgb(244, 114, 182);
        p.female_glow = rgb(244, 92, 174);
        p.female_bg   = rgb(78, 34, 64);
        p.male        = rgb(86, 174, 254);
        p.male_glow   = rgb(56, 162, 255);
        p.male_bg     = rgb(26, 56, 92);
        p.iris_glow   = rgb(139, 92, 246);
        p.overlap     = rgb(245, 176, 65);
        p.overlap_bg  = rgb(72, 53, 26);
        p.purple_bg   = rgb(66, 42, 98);
        p.purple_txt  = rgb(198, 152, 252);
        p.mint        = rgb(78, 222, 186);
        p.green       = rgb(52, 211, 153);
        p.green_bg    = rgb(22, 62, 52);
        p.coral       = rgb(244, 78, 96);
        p.coral_bg    = rgb(78, 28, 38);
        p.needle      = rgb(255, 255, 255);
    } else {
        p.win_bg      = rgb(242, 245, 253);
        p.header_bg   = rgb(255, 255, 255);
        p.header_line = rgb(218, 225, 241);
        p.card_bg     = rgb(255, 255, 255);
        p.card_border = rgb(216, 223, 240);
        p.sum_bg      = rgb(244, 243, 255);
        p.sum_border  = rgb(162, 158, 242);
        p.chart_bg    = rgb(249, 251, 255);
        p.grid        = rgb(216, 223, 238);
        p.primary_bg  = rgb(79, 70, 229);
        p.primary_hov = rgb(99, 102, 241);
        p.sec_bg      = rgb(236, 240, 249);
        p.sec_hov     = rgb(221, 227, 242);
        p.tab_act     = rgb(234, 237, 252);
        p.text        = rgb(20, 26, 43);
        p.muted       = rgb(84, 95, 118);
        p.female      = rgb(222, 38, 122);
        p.female_glow = rgb(246, 72, 158);
        p.female_bg   = rgb(254, 231, 243);
        p.male        = rgb(34, 104, 226);
        p.male_glow   = rgb(58, 146, 255);
        p.male_bg     = rgb(226, 240, 255);
        p.iris_glow   = rgb(139, 92, 246);
        p.overlap     = rgb(202, 122, 8);
        p.overlap_bg  = rgb(254, 243, 214);
        p.purple_bg   = rgb(241, 232, 255);
        p.purple_txt  = rgb(124, 58, 237);
        p.mint        = rgb(13, 148, 136);
        p.green       = rgb(21, 128, 61);
        p.green_bg    = rgb(214, 250, 231);
        p.coral       = rgb(220, 38, 56);
        p.coral_bg    = rgb(254, 228, 234);
        p.needle      = rgb(20, 26, 43);
    }
    return p;
}

enum {
    DS_ACTIVE_DRILL = 0,
    DS_LIVE_PITCH,
    DS_LIVE_RES,
    DS_RESET_DEF,
    DS_RESET_TOAST,
    DS_CANCEL,
    DS_BOOST_ON,
    DS_BOOST_OFF,
    DS_MODE_TOAST,
    DS_TRUST_OFFLINE,
    DS_TRUST_FORMATS,
    DS_TRUST_PILLARS,
    DS_WARN_CLIP,
    DS_WARN_SNR,
    DS_WARN_SHORT,
    DS_WARN_BW,
    DS_OPEN,
    DS_SAVE,
    DS_ONB_TITLE,
    DS_ONB_SUB,
    DS_ONB_FEMALE,
    DS_ONB_FEMALE_DESC,
    DS_ONB_MALE,
    DS_ONB_MALE_DESC,
    DS_ONB_NB,
    DS_ONB_NB_DESC,
    DS_GOAL_LBL,
    DS_SET_IDENTITY,
    DS_NOISE_FILTER_ON,
    DS_CLICK_TIMELINE_HINT,
    DS_PLAY_FROM_FMT,
    DS_PAUSE_BTN,
    DS_PLAY_BTN,
    DS_COUNT
};

static const char *const VGA_DESK_STRS[DS_COUNT][VGA_NUM_LANGS] = {
    [DS_ACTIVE_DRILL] = {
        "Practice Drill", "Aktive Übung", "Ejercicio práctico", "Exercice actif", "Esercizio attivo",
        "Exercício ativo", "Actieve oefening", "Ćwiczenie", "Упражнение", "練習ドリル"
    },
    [DS_LIVE_PITCH] = {
        "Live Pitch", "Live-Tonhöhe", "Tono en vivo", "Hauteur live", "Tono live",
        "Tom ao vivo", "Live toonhoogte", "Ton na żywo", "Тон онлайн", "ライブ音高"
    },
    [DS_LIVE_RES] = {
        "Live Resonance", "Live-Resonanz", "Resonancia en vivo", "Résonance live", "Risonanza live",
        "Ressonância live", "Live resonantie", "Rezonans", "Резонанс", "ライブ共鳴"
    },
    [DS_RESET_DEF] = {
        "Reset Settings to Defaults", "Standardeinstellungen wiederherstellen", "Restablecer ajustes",
        "Réinitialiser les paramètres", "Ripristina predefiniti", "Restaurar padrões",
        "Standaardwaarden herstellen", "Przywróć domyślne", "Сбросить настройки", "初期設定に戻す"
    },
    [DS_RESET_TOAST] = {
        "Settings reset to defaults", "Einstellungen zurückgesetzt", "Ajustes restablecidos",
        "Paramètres réinitialisés", "Impostazioni ripristinate", "Configurações restauradas",
        "Instellingen hersteld", "Przywrócono domyślne", "Настройки сброшены", "設定をリセットしました"
    },
    [DS_CANCEL] = {
        "Cancel", "Abbrechen", "Cancelar", "Annuler", "Annulla",
        "Cancelar", "Annuleren", "Anuluj", "Отмена", "キャンセル"
    },
    [DS_BOOST_ON] = {
        "WAV Boost: ON", "WAV-Boost: EIN", "Boost WAV: SÍ", "Boost WAV : OUI", "Boost WAV: SÌ",
        "Boost WAV: SIM", "WAV-boost: AAN", "Boost WAV: WŁ.", "Усил. WAV: ВКЛ", "WAV増幅: ON"
    },
    [DS_BOOST_OFF] = {
        "WAV Boost: OFF", "WAV-Boost: AUS", "Boost WAV: NO", "Boost WAV : NON", "Boost WAV: NO",
        "Boost WAV: NÃO", "WAV-boost: UIT", "Boost WAV: WYŁ.", "Усил. WAV: ВЫКЛ", "WAV増幅: OFF"
    },
    [DS_MODE_TOAST] = {
        "Explanation style", "Erklärungsstil", "Estilo de explicación", "Style d'explication", "Stile spiegazione",
        "Estilo de explicação", "Uitlegstijl", "Styl wyjaśnień", "Режим отчёта", "表示スタイル"
    },
    [DS_TRUST_OFFLINE] = {
        "100% Offline", "100 % Offline", "100 % Sin conexión", "100 % Hors ligne", "100% Offline",
        "100% Offline", "100% Offline", "100% Offline", "100% Офлайн", "100% オフライン"
    },
    [DS_TRUST_FORMATS] = {
        "WAV · MP3 · FLAC · OGG", "WAV · MP3 · FLAC · OGG", "WAV · MP3 · FLAC · OGG",
        "WAV · MP3 · FLAC · OGG", "WAV · MP3 · FLAC · OGG", "WAV · MP3 · FLAC · OGG",
        "WAV · MP3 · FLAC · OGG", "WAV · MP3 · FLAC · OGG", "WAV · MP3 · FLAC · OGG", "WAV · MP3 · FLAC · OGG"
    },
    [DS_TRUST_PILLARS] = {
        "5 Voice Pillars", "5 Stimm-Säulen", "5 Pilares Vocales", "5 Piliers Vocaux", "5 Pilastri Vocali",
        "5 Pilares Vocais", "5 Stempijlers", "5 Filarów Głosu", "5 параметров", "5つの音響指標"
    },
    [DS_WARN_CLIP] = {
        "Clipping detected", "Übersteuerung erkannt", "Saturación detectada", "Écrêtage détecté", "Clipping rilevato",
        "Ceifamento detectado", "Clipping gedetecteerd", "Wykryto przesterowanie", "Обнаружен клиппинг", "音割れを検出"
    },
    [DS_WARN_SNR] = {
        "High background noise", "Hohes Hintergrundrauschen", "Ruido de fondo alto", "Bruit de fond élevé",
        "Rumore di fondo alto", "Ruído de fundo alto", "Veel achtergrondlawaai", "Wysoki szum tła",
        "Высокий шум фона", "背景ノイズが高い"
    },
    [DS_WARN_SHORT] = {
        "Short speech sample", "Kurze Sprachprobe", "Muestra de voz corta", "Échantillon vocal court",
        "Campione vocale breve", "Amostra de fala curta", "Kort spraakfragment", "Krótka próbka mowy",
        "Короткий фрагмент речи", "音声サンプルが短い"
    },
    [DS_WARN_BW] = {
        "Limited bandwidth (narrowband)", "Begrenzte Bandbreite (Schmalband)", "Ancho de banda limitado",
        "Bande passante limitée", "Banda limitata", "Largura de banda limitada", "Beperkte bandbreedte",
        "Ograniczone pasmo", "Узкая полоса частот", "帯域幅が狭い"
    },
    [DS_OPEN] = {
        "Open", "Öffnen", "Abrir", "Ouvrir", "Apri", "Abrir", "Openen", "Otwórz", "Открыть", "開く"
    },
    [DS_SAVE] = {
        "Save", "Speichern", "Guardar", "Enregistrer", "Salva", "Guardar", "Opslaan", "Zapisz", "Сохранить", "保存"
    },
    [DS_ONB_TITLE] = {
        "Choose Your Identity & Voice Goal",
        "Identität & Stimmziel wählen",
        "Elige tu identidad y objetivo vocal",
        "Choisissez votre identité et objectif vocal",
        "Scegli la tua identità e obiettivo vocale",
        "Escolha sua identidade e objetivo vocal",
        "Kies je identiteit en stemdoel",
        "Wybierz tożsamość i cel głosowy",
        "Выберите идентичность и цель голоса",
        "アイデンティティと声の目標を選択"
    },
    [DS_ONB_SUB] = {
        "Stored privately on this device to tailor coaching targets and practice drills. Change anytime.",
        "Lokal auf diesem Gerät gespeichert, um Coaching-Ziele und Übungen anzupassen. Jederzeit änderbar.",
        "Se guarda localmente para personalizar objetivos de entrenamiento y ejercicios. Cambiable en cualquier momento.",
        "Enregistré localement pour adapter les objectifs de coaching et les exercices. Modifiable à tout moment.",
        "Salvato localmente per personalizzare obiettivi e esercizi di coaching. Modificabile in qualsiasi momento.",
        "Salvo localmente para personalizar metas e exercícios de treinamento. Alterável a qualquer momento.",
        "Lokaal opgeslagen om coachingdoelen en oefeningen op maat te maken. Altijd aanpasbaar.",
        "Przechowywane lokalnie, aby dopasować cele treningowe i ćwiczenia. Można zmienić w dowolnym momencie.",
        "Хранится локально для настройки целей и упражнений. Можно изменить в любое время.",
        "コーチング目標と練習ドリルを調整するため端末内にのみ保存されます。いつでも変更できます。"
    },
    [DS_ONB_FEMALE] = {
        "Female", "Weiblich", "Femenino", "Féminin", "Femminile", "Feminino", "Vrouwelijk", "Kobieta", "Женский", "女性"
    },
    [DS_ONB_FEMALE_DESC] = {
        "Brighter resonance, lifted F1/F2 vowel brightness, and higher conversational pitch range",
        "Hellere Resonanz, angehobene Vokal-Brillanz (F1/F2) und höhere Sprechstimmlage",
        "Resonancia más brillante, mayor brillo vocálico F1/F2 y rango tonal conversacional alto",
        "Résonance plus claire, brillance vocalique F1/F2 accrue et registre conversationnel haut",
        "Risonanza più brillante, chiarezza vocalica F1/F2 e registro conversazionale acuto",
        "Ressonância mais brilhante, clareza vocálica F1/F2 e faixa tonal conversacional alta",
        "Heldere resonantie, verlichte F1/F2-klinkerhelderheid en hoger spreekbereik",
        "Jaśniejszy rezonans, podniesiona barwa F1/F2 i wyższy rejestr konwersacyjny",
        "Более светлый резонанс, высокая яркость гласных F1/F2 и высокий речевой диапазон",
        "明るい共鳴、高めのF1/F2母音の響き、および高めの会話ピッチ域を目標にします"
    },
    [DS_ONB_MALE] = {
        "Male", "Männlich", "Masculino", "Masculin", "Maschile", "Masculino", "Mannelijk", "Mężczyzna", "Мужской", "男性"
    },
    [DS_ONB_MALE_DESC] = {
        "Warmer chest-grounded resonance, fuller lower formants, and grounded low pitch register",
        "Wärmere Brustresonanz, tiefere Formanten und ruhigere tiefe Sprechstimmlage",
        "Resonancia más cálida de pecho, formantes más graves y registro tonal bajo",
        "Résonance thoracique plus chaude, formants plus graves et registre vocal grave",
        "Risonanza di petto più calda, formanti più profondi e registro grave stabile",
        "Ressonância peitoral mais encorpada, formantes graves e registro vocal baixo",
        "Warmere borstresonantie, lagere formanten en stabiel laag stemregister",
        "Cieplejszy rezonans piersiowy, niższe formanty i spokojniejszy niski rejestr",
        "Более тёплый грудной резонанс, низкие форманты и глубокий речевой регистр",
        "温かみのある胸声共鳴、低めのフォルマント、落ち着いた低音域を目標にします"
    },
    [DS_ONB_NB] = {
        "Nonbinary", "Non-binär", "No binario", "Non-binaire", "Non binario", "Não binário", "Non-binair", "Niebinarna", "Небинарный", "ノンバイナリー"
    },
    [DS_ONB_NB_DESC] = {
        "Balanced neutral resonance and flexible center/overlap conversational pitch register",
        "Ausgewogene neutrale Resonanz und flexibler mittlerer Stimmbereich",
        "Resonancia neutra equilibrada y registro conversacional central flexible",
        "Résonance neutre équilibrée et registre vocal central flexible",
        "Risonanza neutra bilanciata e registro conversazionale centrale flessibile",
        "Ressonância neutra equilibrada e registro vocal central flexível",
        "Gebalanceerde neutrale resonantie en flexibel midden-stemregister",
        "Zrównoważony neutralny rezonans i elastyczny rejestr środkowy",
        "Сбалансированный нейтральный резонанс и гибкий средний диапазон",
        "バランスの取れた中性的共鳴と柔軟な中間ピッチ域を目標にします"
    },
    [DS_GOAL_LBL] = {
        "Voice Goal", "Stimmziel", "Objetivo vocal", "Objectif vocal", "Obiettivo vocale",
        "Objetivo vocal", "Stemdoel", "Cel głosowy", "Цель голоса", "音声目標"
    },
    [DS_SET_IDENTITY] = {
        "Voice Identity / Goal", "Stimm-Identität / Ziel", "Identidad / Objetivo vocal",
        "Identité / Objectif vocal", "Identità / Obiettivo vocale", "Identidade / Objetivo vocal",
        "Stemidentiteit / Doel", "Tożsamość / Cel głosowy", "Идентичность / Цель", "声のアイデンティティ / 目標"
    },
    [DS_NOISE_FILTER_ON] = {
        "Noise Filter", "Rauschfilter", "Filtro de ruido", "Filtre anti-bruit",
        "Filtro antirumore", "Filtro de ruído", "Ruisfilter", "Filtr szumu",
        "Фильтр шума", "ノイズフィルター"
    },
    [DS_CLICK_TIMELINE_HINT] = {
        "Click or drag timeline to play from there",
        "Klicken/Ziehen in der Zeitleiste startet Wiedergabe dort",
        "Haz clic o arrastra en la línea para reproducir desde ahí",
        "Cliquez ou glissez sur la courbe pour écouter à cet endroit",
        "Clicca o trascina sulla timeline per ascoltare da quel punto",
        "Clique ou arraste na linha para ouvir a partir dali",
        "Klik of sleep op de tijdlijn om vanaf daar af te spelen",
        "Kliknij lub przeciągnij na osi czasu, aby odtworzyć od tego miejsca",
        "Нажмите или потяните по графику для воспроизведения с этой точки",
        "タイムラインをクリック／ドラッグするとその位置から再生します"
    },
    [DS_PLAY_FROM_FMT] = {
        "Click to play from %.2fs", "Klicken: Wiedergabe ab %.2fs", "Clic para reproducir desde %.2fs",
        "Cliquer pour lire dès %.2fs", "Clic per riprodurre da %.2fs", "Clique para ouvir de %.2fs",
        "Klik om af te spelen vanaf %.2fs", "Kliknij, aby odtworzyć od %.2fs", "Нажмите для воспр. с %.2fс",
        "クリックして %.2f秒 から再生"
    },
    [DS_PAUSE_BTN] = {
        "Pause", "Pause", "Pausa", "Pause", "Pausa", "Pausa", "Pauze", "Pauza", "Пауза", "一時停止"
    },
    [DS_PLAY_BTN] = {
        "Play", "Abspielen", "Reproducir", "Lire", "Riproduci", "Ouvir", "Afspelen", "Odtwórz", "Воспр.", "再生"
    }
};

static inline const char *vga_desk_str(int li, int k) {
    if (li < 0 || li >= VGA_NUM_LANGS) li = 0;
    if (k < 0 || k >= DS_COUNT) return "";
    return VGA_DESK_STRS[k][li];
}


/* Shared 32-bit Software Canvas State */
static uint32_t *g_px = NULL;
static int       g_mem_w = 0, g_mem_h = 0;
static int       g_clip_x0 = 0, g_clip_y0 = 0, g_clip_x1 = 0, g_clip_y1 = 0;
static int       g_header_h = 52;
static int       g_painting_export = 0;

static inline double vga_sc(void) { return (g_draw_scale > 0.5) ? g_draw_scale : 1.0; }
static inline int vga_sx(double v) { return (int)floor(v * vga_sc() + 0.5); }

static inline void set_sw_clip_phys(int x0, int y0, int x1, int y1) {
    g_clip_x0 = (x0 > 0) ? x0 : 0;
    g_clip_y0 = (y0 > 0) ? y0 : 0;
    g_clip_x1 = (x1 < g_mem_w) ? x1 : g_mem_w;
    g_clip_y1 = (y1 < g_mem_h) ? y1 : g_mem_h;
}

static inline void set_sw_clip(int x0, int y0, int x1, int y1) {
    double s = vga_sc();
    set_sw_clip_phys((int)floor((double)x0 * s), (int)floor((double)y0 * s),
                     (int)ceil((double)x1 * s), (int)ceil((double)y1 * s));
}

static inline uint32_t col_to_dib(uint32_t colref) {
    return ((colref & 0xFFU) << 16) | (colref & 0xFF00U) | ((colref >> 16) & 0xFFU) | 0xFF000000U;
}

static inline void blend_px_raw(int x, int y, uint32_t sr, uint32_t sg, uint32_t sb, double a) {
    if (!g_px || x < g_clip_x0 || x >= g_clip_x1 || y < g_clip_y0 || y >= g_clip_y1 || a <= 0.002) return;
    int idx = y * g_mem_w + x;
    if (a >= 0.996) {
        g_px[idx] = 0xFF000000U | (sr << 16) | (sg << 8) | sb;
        return;
    }
    uint32_t dst = g_px[idx];
    uint32_t dr = (dst >> 16) & 0xFFU, dg = (dst >> 8) & 0xFFU, db = dst & 0xFFU;
    double ia = 1.0 - a;
    uint32_t nr = (uint32_t)((double)dr * ia + (double)sr * a + 0.5);
    uint32_t ng = (uint32_t)((double)dg * ia + (double)sg * a + 0.5);
    uint32_t nb = (uint32_t)((double)db * ia + (double)sb * a + 0.5);
    if (nr > 255U) nr = 255U;
    if (ng > 255U) ng = 255U;
    if (nb > 255U) nb = 255U;
    g_px[idx] = 0xFF000000U | (nr << 16) | (ng << 8) | nb;
}

static void gdi_dim_backdrop(int top_y, int W, int H, int dark) {
    (void)W; (void)H;
    if (!g_px || g_mem_w <= 0 || g_mem_h <= 0) return;
    ensure_px_ready();
    int py_start = vga_sx((double)top_y);
    uint32_t a = dark ? 116U : 68U; /* ~45% dark / ~27% light dim */
    uint32_t ia = 256U - a;
    uint32_t sr = dark ? 6U : 16U, sg = dark ? 8U : 20U, sb = dark ? 14U : 34U;
    int x0 = (0 > g_clip_x0) ? 0 : g_clip_x0;
    int y0 = (py_start > g_clip_y0) ? py_start : g_clip_y0;
    int x1 = (g_mem_w < g_clip_x1) ? g_mem_w : g_clip_x1;
    int y1 = (g_mem_h < g_clip_y1) ? g_mem_h : g_clip_y1;
    for (int py = y0; py < y1; ++py) {
        uint32_t *row = g_px + py * g_mem_w;
        for (int px = x0; px < x1; ++px) {
            uint32_t dst = row[px];
            uint32_t dr = (dst >> 16) & 0xFFU, dg = (dst >> 8) & 0xFFU, db = dst & 0xFFU;
            uint32_t nr = (dr * ia + sr * a) >> 8;
            uint32_t ng = (dg * ia + sg * a) >> 8;
            uint32_t nb = (db * ia + sb * a) >> 8;
            row[px] = 0xFF000000U | (nr << 16) | (ng << 8) | nb;
        }
    }
}

static void gdi_card_shadow(VgaCtx hdc, int x, int y, int w, int h, int rad, int dark) {
    (void)hdc;
    if (!g_px || w <= 4 || h <= 4) return;
    ensure_px_ready();
    double s = vga_sc();
    uint32_t sc = dark ? rgb(4, 6, 12) : rgb(18, 24, 42);
    int passes[2][3] = {{6, 8, dark ? 28 : 16}, {3, 4, dark ? 44 : 24}};
    int ix0_skip = (int)ceil(((double)x + 4.0) * s);
    int ix1_skip = (int)floor(((double)(x + w) - 4.0) * s);
    int iy0_skip = (int)ceil(((double)y + 4.0) * s);
    int iy1_skip = (int)floor(((double)(y + h) - 4.0) * s);
    for (int p = 0; p < 2; ++p) {
        double pad = (double)passes[p][0] * s;
        double yoff = (double)passes[p][1] * s;
        double alpha = (double)passes[p][2] / 255.0;
        double sx = (double)x * s - pad;
        double sy = (double)y * s - pad + yoff;
        double sw = (double)w * s + pad * 2.0;
        double sh = (double)h * s + pad * 2.0;
        double hx = 0.5 * sw, hy = 0.5 * sh;
        double cx = sx + hx, cy = sy + hy;
        double rr = 0.5 * (double)rad * s + pad;
        if (rr > hx) rr = hx;
        if (rr > hy) rr = hy;
        int x0 = (int)floor(sx) - 1; if (x0 < g_clip_x0) x0 = g_clip_x0;
        int y0 = (int)floor(sy) - 1; if (y0 < g_clip_y0) y0 = g_clip_y0;
        int x1 = (int)ceil(sx + sw) + 1; if (x1 > g_clip_x1) x1 = g_clip_x1;
        int y1 = (int)ceil(sy + sh) + 1; if (y1 > g_clip_y1) y1 = g_clip_y1;
        uint32_t sr = sc & 0xFFU, sg = (sc >> 8) & 0xFFU, sb = (sc >> 16) & 0xFFU;
        for (int py = y0; py < y1; ++py) {
            double qy = fabs(((double)py + 0.5) - cy) - hy + rr;
            double oy = (qy > 0.0) ? qy : 0.0;
            int row_skip = (py >= iy0_skip && py < iy1_skip && ix1_skip > ix0_skip);
            for (int px = x0; px < x1; ++px) {
                if (row_skip && px >= ix0_skip && px < ix1_skip) {
                    px = ix1_skip - 1;
                    continue;
                }
                double qx = fabs(((double)px + 0.5) - cx) - hx + rr;
                double ox = (qx > 0.0) ? qx : 0.0;
                double m = (qx > qy) ? qx : qy;
                double d = sqrt(ox * ox + oy * oy) + ((m < 0.0) ? m : 0.0) - rr;
                if (d < 0.5) {
                    double cov = 0.5 - d; if (cov > 1.0) cov = 1.0;
                    blend_px_raw(px, py, sr, sg, sb, cov * alpha);
                }
            }
        }
    }
}


static void gdi_fill_rect(VgaCtx hdc, int x, int y, int w, int h, uint32_t col) {
    (void)hdc;
    if (!g_px || w <= 0 || h <= 0) return;
    ensure_px_ready();
    int px0 = vga_sx((double)x), py0 = vga_sx((double)y);
    int px1 = vga_sx((double)(x + w)), py1 = vga_sx((double)(y + h));
    if (px1 <= px0 && w > 0) px1 = px0 + 1;
    if (py1 <= py0 && h > 0) py1 = py0 + 1;
    int x0 = (px0 > g_clip_x0) ? px0 : g_clip_x0;
    int y0 = (py0 > g_clip_y0) ? py0 : g_clip_y0;
    int x1 = (px1 < g_clip_x1) ? px1 : g_clip_x1;
    int y1 = (py1 < g_clip_y1) ? py1 : g_clip_y1;
    if (x0 >= x1 || y0 >= y1) return;
    uint32_t dc = col_to_dib(col);
    for (int py = y0; py < y1; ++py) {
        uint32_t *row = g_px + py * g_mem_w;
        for (int px = x0; px < x1; ++px) row[px] = dc;
    }
}

static void gdi_fill_rect_alpha(VgaCtx hdc, int x, int y, int w, int h, uint32_t col, double alpha) {
    (void)hdc;
    if (!g_px || w <= 0 || h <= 0 || alpha <= 0.003) return;
    ensure_px_ready();
    int px0 = vga_sx((double)x), py0 = vga_sx((double)y);
    int px1 = vga_sx((double)(x + w)), py1 = vga_sx((double)(y + h));
    if (px1 <= px0 && w > 0) px1 = px0 + 1;
    if (py1 <= py0 && h > 0) py1 = py0 + 1;
    int x0 = (px0 > g_clip_x0) ? px0 : g_clip_x0;
    int y0 = (py0 > g_clip_y0) ? py0 : g_clip_y0;
    int x1 = (px1 < g_clip_x1) ? px1 : g_clip_x1;
    int y1 = (py1 < g_clip_y1) ? py1 : g_clip_y1;
    if (x0 >= x1 || y0 >= y1) return;
    uint32_t a = (uint32_t)(vga_clamp(alpha, 0.0, 1.0) * 256.0 + 0.5);
    if (a == 0) return;
    if (a >= 256U) {
        gdi_fill_rect(hdc, x, y, w, h, col);
        return;
    }
    uint32_t ia = 256U - a;
    uint32_t sr = col & 0xFFU, sg = (col >> 8) & 0xFFU, sb = (col >> 16) & 0xFFU;
    for (int py = y0; py < y1; ++py) {
        uint32_t *row = g_px + py * g_mem_w;
        for (int px = x0; px < x1; ++px) {
            uint32_t dst = row[px];
            uint32_t dr = (dst >> 16) & 0xFFU, dg = (dst >> 8) & 0xFFU, db = dst & 0xFFU;
            uint32_t nr = (dr * ia + sr * a) >> 8;
            uint32_t ng = (dg * ia + sg * a) >> 8;
            uint32_t nb = (db * ia + sb * a) >> 8;
            row[px] = 0xFF000000U | (nr << 16) | (ng << 8) | nb;
        }
    }
}

static void gdi_radial_glow(int cx_log, int cy_log, int rad_log, uint32_t col, double peak_alpha) {
    if (!g_px || rad_log <= 2 || peak_alpha <= 0.004) return;
    ensure_px_ready();
    double s = vga_sc();
    double cx = (double)cx_log * s, cy = (double)cy_log * s;
    double rad = (double)rad_log * s;
    double inv_r2 = 1.0 / (rad * rad);
    int x0 = (int)floor(cx - rad); if (x0 < g_clip_x0) x0 = g_clip_x0;
    int y0 = (int)floor(cy - rad); if (y0 < g_clip_y0) y0 = g_clip_y0;
    int x1 = (int)ceil(cx + rad);  if (x1 > g_clip_x1) x1 = g_clip_x1;
    int y1 = (int)ceil(cy + rad);  if (y1 > g_clip_y1) y1 = g_clip_y1;
    if (x0 >= x1 || y0 >= y1) return;
    uint32_t sr = col & 0xFFU, sg = (col >> 8) & 0xFFU, sb = (col >> 16) & 0xFFU;
    double pk256 = vga_clamp(peak_alpha, 0.0, 1.0) * 256.0;
    for (int py = y0; py < y1; ++py) {
        double dy = ((double)py + 0.5) - cy;
        double dy2 = dy * dy;
        uint32_t *row = g_px + py * g_mem_w;
        for (int px = x0; px < x1; ++px) {
            double dx = ((double)px + 0.5) - cx;
            double u = (dx * dx + dy2) * inv_r2;
            if (u >= 1.0) continue;
            double om = 1.0 - u;
            uint32_t a = (uint32_t)(pk256 * om * om + 0.5);
            if (a == 0) continue;
            uint32_t ia = 256U - a;
            uint32_t dst = row[px];
            uint32_t dr = (dst >> 16) & 0xFFU, dg = (dst >> 8) & 0xFFU, db = dst & 0xFFU;
            uint32_t nr = (dr * ia + sr * a) >> 8;
            uint32_t ng = (dg * ia + sg * a) >> 8;
            uint32_t nb = (db * ia + sb * a) >> 8;
            row[px] = 0xFF000000U | (nr << 16) | (ng << 8) | nb;
        }
    }
}

static void gdi_ambient_aurora(int W, int H, const ThemePal *pal) {
    int dark = (strcmp(g_theme, "dark") == 0);
    int rad = (W > 900) ? 380 : 280;
    gdi_radial_glow(W * 16 / 100, g_header_h + 90, rad, pal->female_glow, dark ? 0.095 : 0.135);
    gdi_radial_glow(W * 84 / 100, g_header_h + 90, rad, pal->male_glow,   dark ? 0.095 : 0.135);
    gdi_radial_glow(W / 2, H - 40, rad, pal->iris_glow, dark ? 0.060 : 0.080);
}

static void gdi_line_aa(double x1, double y1, double x2, double y2, uint32_t col, double width, double alpha);

static void gdi_round_rect_grad(
    VgaCtx hdc, int x, int y, int w, int h, int r,
    uint32_t fill_top, uint32_t fill_bot, uint32_t border, int bw, int spec_top_dark
) {
    (void)hdc;
    if (!g_px || w <= 0 || h <= 0) return;
    ensure_px_ready();
    double s = vga_sc();

    double hx = 0.5 * (double)w * s, hy = 0.5 * (double)h * s;
    double cx = (double)x * s + hx, cy = (double)y * s + hy;
    double rad = 0.5 * (double)r * s;
    double min_h = (hx < hy) ? hx : hy;
    if (rad < 0.0) rad = 0.0;
    if (rad > min_h) rad = min_h;
    if (bw < 0) bw = 0;
    double bwf = (double)bw * s;

    int x0 = (int)floor((double)x * s) - 1; if (x0 < g_clip_x0) x0 = g_clip_x0;
    int y0 = (int)floor((double)y * s) - 1; if (y0 < g_clip_y0) y0 = g_clip_y0;
    int x1 = (int)ceil((double)(x + w) * s) + 1; if (x1 > g_clip_x1) x1 = g_clip_x1;
    int y1 = (int)ceil((double)(y + h) * s) + 1; if (y1 > g_clip_y1) y1 = g_clip_y1;
    if (x0 >= x1 || y0 >= y1) return;

    uint32_t br = border & 0xFFU, bg = (border >> 8) & 0xFFU, bb = (border >> 16) & 0xFFU;
    double inner_r = hx - rad - bwf - 1.5;
    double inner_ry = hy - rad - bwf - 1.5;
    int fast_ix0 = (int)ceil(cx - inner_r);
    int fast_ix1 = (int)floor(cx + inner_r);
    if (fast_ix0 < x0) fast_ix0 = x0;
    if (fast_ix1 > x1) fast_ix1 = x1;
    double top_y = cy - hy;
    double span_y = (hy * 2.0 > 1.0) ? (hy * 2.0) : 1.0;

    for (int py = y0; py < y1; ++py) {
        double fy = (double)py + 0.5;
        double ty = vga_clamp((fy - top_y) / span_y, 0.0, 1.0);
        uint32_t fill = blend_rgb(fill_top, fill_bot, ty);
        uint32_t fill_dib = col_to_dib(fill);
        uint32_t fr = fill & 0xFFU, fg = (fill >> 8) & 0xFFU, fb = (fill >> 16) & 0xFFU;

        double dy = fabs(fy - cy);
        int do_fast = (inner_r > 2.0 && inner_ry > 0.5 && dy <= hy - bwf - 1.5 && dy <= hy - rad + 0.5 && fast_ix1 > fast_ix0);
        uint32_t *row = g_px + py * g_mem_w;
        double qy = dy - hy + rad;
        double oy = (qy > 0.0) ? qy : 0.0;

        for (int px = x0; px < x1; ++px) {
            if (do_fast && px == fast_ix0) {
                for (int kx = fast_ix0; kx < fast_ix1; ++kx) row[kx] = fill_dib;
                px = fast_ix1 - 1;
                continue;
            }
            double fx = (double)px + 0.5;
            double qx = fabs(fx - cx) - hx + rad;
            double ox = (qx > 0.0) ? qx : 0.0;
            double m = (qx > qy) ? qx : qy;
            double d = sqrt(ox * ox + oy * oy) + ((m < 0.0) ? m : 0.0) - rad;
            if (d >= 0.5) continue;
            double outer = 0.5 - d;
            if (outer > 1.0) outer = 1.0;

            if (bw > 0) {
                double icov = 0.5 - (d + bwf);
                if (icov < 0.0) icov = 0.0;
                else if (icov > 1.0) icov = 1.0;
                if (icov >= 0.998 && outer >= 0.998) {
                    row[px] = fill_dib;
                } else {
                    uint32_t sr = (uint32_t)((double)br * (1.0 - icov) + (double)fr * icov + 0.5);
                    uint32_t sg = (uint32_t)((double)bg * (1.0 - icov) + (double)fg * icov + 0.5);
                    uint32_t sb = (uint32_t)((double)bb * (1.0 - icov) + (double)fb * icov + 0.5);
                    blend_px_raw(px, py, sr, sg, sb, outer);
                }
            } else {
                if (outer >= 0.998) row[px] = fill_dib;
                else blend_px_raw(px, py, fr, fg, fb, outer);
            }
        }
    }
    /* Subtle 1px inner top specular glass highlight */
    if (spec_top_dark >= 0 && w > r + 8 && h > 16) {
        int inset = (r / 2) + 4;
        uint32_t scol = spec_top_dark ? rgb(255, 255, 255) : rgb(255, 255, 255);
        double salpha = spec_top_dark ? 0.075 : 0.65;
        gdi_line_aa((double)(x + inset), (double)(y + 1) + 0.5, (double)(x + w - inset), (double)(y + 1) + 0.5, scol, 1.0, salpha);
    }
}

static void gdi_studio_card(VgaCtx hdc, int x, int y, int w, int h, int r, uint32_t base_bg, uint32_t border, int bw) {
    int dark = (strcmp(g_theme, "dark") == 0);
    uint32_t top_c = dark ? blend_rgb(base_bg, rgb(255, 255, 255), 0.050) : base_bg;
    uint32_t bot_c = dark ? blend_rgb(base_bg, rgb(6, 8, 15), 0.20) : blend_rgb(base_bg, rgb(232, 237, 250), 0.26);
    gdi_round_rect_grad(hdc, x, y, w, h, r, top_c, bot_c, border, bw, dark ? 1 : 0);
}

static void gdi_elevated_card(VgaCtx hdc, int x, int y, int w, int h, int r, uint32_t base_bg, uint32_t border, int bw) {
    if (!g_painting_export) {
        int dark = (strcmp(g_theme, "dark") == 0);
        gdi_card_shadow(hdc, x, y, w, h, r, dark);
    }
    gdi_studio_card(hdc, x, y, w, h, r, base_bg, border, bw);
}

static void gdi_radial_glow_in_rrect(
    int x, int y, int w, int h, int r, int bw,
    int cx_log, int cy_log, int rad_log, uint32_t col, double peak_alpha
) {
    if (!g_px || w <= 4 || h <= 4 || rad_log <= 2 || peak_alpha <= 0.004) return;
    ensure_px_ready();
    double s = vga_sc();
    double hx = 0.5 * (double)w * s, hy = 0.5 * (double)h * s;
    double rcx = (double)x * s + hx, rcy = (double)y * s + hy;
    double rr = 0.5 * (double)r * s;
    double min_h = (hx < hy) ? hx : hy;
    if (rr < 0.0) rr = 0.0;
    if (rr > min_h) rr = min_h;
    double bwf = (bw > 0 ? (double)bw : 0.0) * s;

    double cx = (double)cx_log * s, cy = (double)cy_log * s;
    double rad = (double)rad_log * s;
    double inv_r2 = 1.0 / (rad * rad);

    int bx0 = (int)floor((double)x * s + bwf);
    int by0 = (int)floor((double)y * s + bwf);
    int bx1 = (int)ceil((double)(x + w) * s - bwf);
    int by1 = (int)ceil((double)(y + h) * s - bwf);
    int x0 = (int)floor(cx - rad); if (x0 < bx0) x0 = bx0; if (x0 < g_clip_x0) x0 = g_clip_x0;
    int y0 = (int)floor(cy - rad); if (y0 < by0) y0 = by0; if (y0 < g_clip_y0) y0 = g_clip_y0;
    int x1 = (int)ceil(cx + rad);  if (x1 > bx1) x1 = bx1; if (x1 > g_clip_x1) x1 = g_clip_x1;
    int y1 = (int)ceil(cy + rad);  if (y1 > by1) y1 = by1; if (y1 > g_clip_y1) y1 = g_clip_y1;
    if (x0 >= x1 || y0 >= y1) return;

    uint32_t sr = col & 0xFFU, sg = (col >> 8) & 0xFFU, sb = (col >> 16) & 0xFFU;
    double pk256 = vga_clamp(peak_alpha, 0.0, 1.0) * 256.0;
    int safe_x0 = (int)ceil(rcx - hx + bwf + 1.0);
    int safe_x1 = (int)floor(rcx + hx - bwf - 1.0);

    for (int py = y0; py < y1; ++py) {
        double fy = (double)py + 0.5;
        double qy = fabs(fy - rcy) - hy + rr;
        double oy = (qy > 0.0) ? qy : 0.0;
        int fast_row = (qy <= -1.5 && safe_x1 > safe_x0);
        double dy = fy - cy;
        double dy2 = dy * dy;
        uint32_t *row = g_px + py * g_mem_w;
        for (int px = x0; px < x1; ++px) {
            double fx = (double)px + 0.5;
            double dx = fx - cx;
            double u = (dx * dx + dy2) * inv_r2;
            if (u >= 1.0) continue;
            double icov = 1.0;
            if (!(fast_row && px >= safe_x0 && px < safe_x1)) {
                double qx = fabs(fx - rcx) - hx + rr;
                double ox = (qx > 0.0) ? qx : 0.0;
                double m = (qx > qy) ? qx : qy;
                double d = sqrt(ox * ox + oy * oy) + ((m < 0.0) ? m : 0.0) - rr;
                icov = 0.5 - (d + bwf);
                if (icov <= 0.0) continue;
                if (icov > 1.0) icov = 1.0;
            }
            double om = 1.0 - u;
            uint32_t a = (uint32_t)(pk256 * om * om * icov + 0.5);
            if (a == 0) continue;
            uint32_t ia = 256U - a;
            uint32_t dst = row[px];
            uint32_t dr = (dst >> 16) & 0xFFU, dg = (dst >> 8) & 0xFFU, db = dst & 0xFFU;
            uint32_t nr = (dr * ia + sr * a) >> 8;
            uint32_t ng = (dg * ia + sg * a) >> 8;
            uint32_t nb = (db * ia + sb * a) >> 8;
            row[px] = 0xFF000000U | (nr << 16) | (ng << 8) | nb;
        }
    }
}

static void gdi_radiance_card(
    VgaCtx hdc, int x, int y, int w, int h, int r,
    uint32_t base_bg, uint32_t border, int bw, const ThemePal *pal, double strength
) {
    int dark = (strcmp(g_theme, "dark") == 0);
    if (!g_painting_export) gdi_card_shadow(hdc, x, y, w, h, r, dark);
    gdi_studio_card(hdc, x, y, w, h, r, base_bg, border, bw);
    if (w <= 24 || h <= 20 || strength <= 0.01) return;
    int rad = (w > 540) ? 235 : (w / 2 + 36);
    int off_x = (w < 460) ? 58 : 108;
    double a_lr = (dark ? 0.175 : 0.215) * strength;
    double a_mid = (dark ? 0.085 : 0.110) * strength;
    gdi_radial_glow_in_rrect(x, y, w, h, r, bw, x + off_x, y + 42, rad, pal->female_glow, a_lr);
    gdi_radial_glow_in_rrect(x, y, w, h, r, bw, x + w - off_x, y + 42, rad, pal->male_glow, a_lr);
    gdi_radial_glow_in_rrect(x, y, w, h, r, bw, x + w / 2, y + h - 12, rad - 25, pal->iris_glow, a_mid);
}

static void gdi_round_rect(VgaCtx hdc, int x, int y, int w, int h, int r, uint32_t fill, uint32_t border, int bw) {
    (void)hdc;
    if (!g_px || w <= 0 || h <= 0) return;
    ensure_px_ready();
    double s = vga_sc();

    double hx = 0.5 * (double)w * s, hy = 0.5 * (double)h * s;
    double cx = (double)x * s + hx, cy = (double)y * s + hy;
    double rad = 0.5 * (double)r * s;
    double min_h = (hx < hy) ? hx : hy;
    if (rad < 0.0) rad = 0.0;
    if (rad > min_h) rad = min_h;
    if (bw < 0) bw = 0;
    double bwf = (double)bw * s;

    int x0 = (int)floor((double)x * s) - 1; if (x0 < g_clip_x0) x0 = g_clip_x0;
    int y0 = (int)floor((double)y * s) - 1; if (y0 < g_clip_y0) y0 = g_clip_y0;
    int x1 = (int)ceil((double)(x + w) * s) + 1; if (x1 > g_clip_x1) x1 = g_clip_x1;
    int y1 = (int)ceil((double)(y + h) * s) + 1; if (y1 > g_clip_y1) y1 = g_clip_y1;
    if (x0 >= x1 || y0 >= y1) return;

    uint32_t fill_dib = col_to_dib(fill);
    uint32_t fr = fill & 0xFFU, fg = (fill >> 8) & 0xFFU, fb = (fill >> 16) & 0xFFU;
    uint32_t br = border & 0xFFU, bg = (border >> 8) & 0xFFU, bb = (border >> 16) & 0xFFU;
    double inner_r = hx - rad - bwf - 1.5;
    double inner_ry = hy - rad - bwf - 1.5;
    int fast_ix0 = (int)ceil(cx - (hx - rad - bwf - 1.5));
    int fast_ix1 = (int)floor(cx + (hx - rad - bwf - 1.5));
    if (fast_ix0 < x0) fast_ix0 = x0;
    if (fast_ix1 > x1) fast_ix1 = x1;

    for (int py = y0; py < y1; ++py) {
        double fy = (double)py + 0.5;
        double dy = fabs(fy - cy);
        int do_fast = (inner_r > 2.0 && inner_ry > 0.5 && dy <= hy - bwf - 1.5 && dy <= hy - rad + 0.5 && fast_ix1 > fast_ix0);
        uint32_t *row = g_px + py * g_mem_w;
        double qy = dy - hy + rad;
        double oy = (qy > 0.0) ? qy : 0.0;

        for (int px = x0; px < x1; ++px) {
            if (do_fast && px == fast_ix0) {
                for (int kx = fast_ix0; kx < fast_ix1; ++kx) row[kx] = fill_dib;
                px = fast_ix1 - 1;
                continue;
            }
            double fx = (double)px + 0.5;
            double qx = fabs(fx - cx) - hx + rad;
            double ox = (qx > 0.0) ? qx : 0.0;
            double m = (qx > qy) ? qx : qy;
            double d = sqrt(ox * ox + oy * oy) + ((m < 0.0) ? m : 0.0) - rad;
            if (d >= 0.5) continue;
            double outer = 0.5 - d;
            if (outer > 1.0) outer = 1.0;

            if (bw > 0) {
                double icov = 0.5 - (d + bwf);
                if (icov < 0.0) icov = 0.0;
                else if (icov > 1.0) icov = 1.0;
                if (icov >= 0.998 && outer >= 0.998) {
                    row[px] = fill_dib;
                } else {
                    uint32_t sr = (uint32_t)((double)br * (1.0 - icov) + (double)fr * icov + 0.5);
                    uint32_t sg = (uint32_t)((double)bg * (1.0 - icov) + (double)fg * icov + 0.5);
                    uint32_t sb = (uint32_t)((double)bb * (1.0 - icov) + (double)fb * icov + 0.5);
                    blend_px_raw(px, py, sr, sg, sb, outer);
                }
            } else {
                if (outer >= 0.998) row[px] = fill_dib;
                else blend_px_raw(px, py, fr, fg, fb, outer);
            }
        }
    }
}

static void gdi_line_aa(double x1, double y1, double x2, double y2, uint32_t col, double width, double alpha) {
    if (!g_px || width <= 0.0 || alpha <= 0.002) return;
    ensure_px_ready();
    double s = vga_sc();
    double ax1 = x1 * s, ay1 = y1 * s, ax2 = x2 * s, ay2 = y2 * s;
    double hw = 0.5 * width * s;
    double pad = hw + 1.5;
    double minx = (ax1 < ax2 ? ax1 : ax2) - pad, maxx = (ax1 > ax2 ? ax1 : ax2) + pad;
    double miny = (ay1 < ay2 ? ay1 : ay2) - pad, maxy = (ay1 > ay2 ? ay1 : ay2) + pad;
    int ix0 = (int)floor(minx); if (ix0 < g_clip_x0) ix0 = g_clip_x0;
    int iy0 = (int)floor(miny); if (iy0 < g_clip_y0) iy0 = g_clip_y0;
    int ix1 = (int)ceil(maxx);  if (ix1 > g_clip_x1) ix1 = g_clip_x1;
    int iy1 = (int)ceil(maxy);  if (iy1 > g_clip_y1) iy1 = g_clip_y1;
    if (ix0 >= ix1 || iy0 >= iy1) return;

    double vx = ax2 - ax1, vy = ay2 - ay1;
    double vlen2 = vx * vx + vy * vy;
    uint32_t sr = col & 0xFFU, sg = (col >> 8) & 0xFFU, sb = (col >> 16) & 0xFFU;

    for (int py = iy0; py < iy1; ++py) {
        double fy = (double)py + 0.5;
        for (int px = ix0; px < ix1; ++px) {
            double fx = (double)px + 0.5;
            double wx = fx - ax1, wy = fy - ay1;
            double dist;
            if (vlen2 < 1e-9) {
                dist = sqrt(wx * wx + wy * wy);
            } else {
                double t = (wx * vx + wy * vy) / vlen2;
                if (t < 0.0) t = 0.0; else if (t > 1.0) t = 1.0;
                double dx = fx - (ax1 + t * vx), dy = fy - (ay1 + t * vy);
                dist = sqrt(dx * dx + dy * dy);
            }
            double cov = 0.5 - (dist - hw);
            if (cov > 0.0) {
                if (cov > 1.0) cov = 1.0;
                blend_px_raw(px, py, sr, sg, sb, cov * alpha);
            }
        }
    }
}

static void gdi_line(VgaCtx hdc, int x1, int y1, int x2, int y2, uint32_t col, int w) {
    (void)hdc;
    gdi_line_aa((double)x1 + 0.5, (double)y1 + 0.5, (double)x2 + 0.5, (double)y2 + 0.5, col, (double)w, 1.0);
}

static void gdi_dashed_line(VgaCtx hdc, int x1, int y1, int x2, int y2, uint32_t col) {
    (void)hdc;
    double dx = (double)(x2 - x1), dy = (double)(y2 - y1);
    double len = sqrt(dx * dx + dy * dy);
    if (len < 1.0) return;
    double ux = dx / len, uy = dy / len;
    for (double pos = 0.0; pos < len; pos += 9.0) {
        double end = pos + 5.0;
        if (end > len) end = len;
        gdi_line_aa((double)x1 + 0.5 + ux * pos, (double)y1 + 0.5 + uy * pos,
                    (double)x1 + 0.5 + ux * end, (double)y1 + 0.5 + uy * end, col, 1.2, 0.85);
    }
}

static void gdi_circle_f(double cx, double cy, double r, uint32_t fill, uint32_t border, double bw, double alpha) {
    if (!g_px || r <= 0.0 || alpha <= 0.002) return;
    ensure_px_ready();
    double s = vga_sc();
    double scx = cx * s, scy = cy * s, sr = r * s, sbw = bw * s;
    int ix0 = (int)floor(scx - sr - 1.5); if (ix0 < g_clip_x0) ix0 = g_clip_x0;
    int iy0 = (int)floor(scy - sr - 1.5); if (iy0 < g_clip_y0) iy0 = g_clip_y0;
    int ix1 = (int)ceil(scx + sr + 1.5);  if (ix1 > g_clip_x1) ix1 = g_clip_x1;
    int iy1 = (int)ceil(scy + sr + 1.5);  if (iy1 > g_clip_y1) iy1 = g_clip_y1;
    if (ix0 >= ix1 || iy0 >= iy1) return;

    uint32_t fr = fill & 0xFFU, fg = (fill >> 8) & 0xFFU, fb = (fill >> 16) & 0xFFU;
    uint32_t br = border & 0xFFU, bg = (border >> 8) & 0xFFU, bb = (border >> 16) & 0xFFU;
    for (int py = iy0; py < iy1; ++py) {
        double dy = ((double)py + 0.5) - scy;
        for (int px = ix0; px < ix1; ++px) {
            double dx = ((double)px + 0.5) - scx;
            double d = sqrt(dx * dx + dy * dy) - sr;
            if (d >= 0.5) continue;
            double outer = 0.5 - d;
            if (outer > 1.0) outer = 1.0;
            if (bw > 0.0) {
                double icov = 0.5 - (d + sbw);
                if (icov < 0.0) icov = 0.0; else if (icov > 1.0) icov = 1.0;
                uint32_t dr = (uint32_t)((double)br * (1.0 - icov) + (double)fr * icov + 0.5);
                uint32_t dg = (uint32_t)((double)bg * (1.0 - icov) + (double)fg * icov + 0.5);
                uint32_t db = (uint32_t)((double)bb * (1.0 - icov) + (double)fb * icov + 0.5);
                blend_px_raw(px, py, dr, dg, db, outer * alpha);
            } else {
                blend_px_raw(px, py, fr, fg, fb, outer * alpha);
            }
        }
    }
}

static void gdi_circle(VgaCtx hdc, int cx, int cy, int r, uint32_t fill, uint32_t border, int bw) {
    (void)hdc;
    gdi_circle_f((double)cx + 0.5, (double)cy + 0.5, (double)r + 0.25, fill, border, (double)bw, 1.0);
}

static void gdi_fill_polygon_aa(const double *pts_x, const double *pts_y, int n_pts, uint32_t fill, double alpha) {
    if (!g_px || n_pts < 3 || alpha <= 0.002) return;
    ensure_px_ready();
    double s = vga_sc();
    double minx = pts_x[0] * s, maxx = minx, miny = pts_y[0] * s, maxy = miny;
    for (int i = 1; i < n_pts; ++i) {
        double px = pts_x[i] * s, py = pts_y[i] * s;
        if (px < minx) minx = px;
        if (px > maxx) maxx = px;
        if (py < miny) miny = py;
        if (py > maxy) maxy = py;
    }
    int ix0 = (int)floor(minx) - 1; if (ix0 < g_clip_x0) ix0 = g_clip_x0;
    int iy0 = (int)floor(miny) - 1; if (iy0 < g_clip_y0) iy0 = g_clip_y0;
    int ix1 = (int)ceil(maxx) + 1;  if (ix1 > g_clip_x1) ix1 = g_clip_x1;
    int iy1 = (int)ceil(maxy) + 1;  if (iy1 > g_clip_y1) iy1 = g_clip_y1;
    if (ix0 >= ix1 || iy0 >= iy1) return;

    uint32_t sr = fill & 0xFFU, sg = (fill >> 8) & 0xFFU, sb = (fill >> 16) & 0xFFU;
    for (int py = iy0; py < iy1; ++py) {
        for (int px = ix0; px < ix1; ++px) {
            int hits = 0;
            for (int sy = 0; sy < 4; ++sy) {
                double qy = (double)py + ((double)sy + 0.5) * 0.25;
                for (int sx = 0; sx < 4; ++sx) {
                    double qx = (double)px + ((double)sx + 0.5) * 0.25;
                    int inside = 0;
                    for (int i = 0, j = n_pts - 1; i < n_pts; j = i++) {
                        double xi = pts_x[i] * s, yi = pts_y[i] * s;
                        double xj = pts_x[j] * s, yj = pts_y[j] * s;
                        if (((yi > qy) != (yj > qy)) &&
                            (qx < (xj - xi) * (qy - yi) / (yj - yi + 1e-12) + xi)) {
                            inside = !inside;
                        }
                    }
                    if (inside) hits++;
                }
            }
            if (hits > 0) blend_px_raw(px, py, sr, sg, sb, ((double)hits / 16.0) * alpha);
        }
    }
}

/* Draws smooth per-pixel horizontal gradient bar (Female Pink -> Overlap -> Male Blue) with AA rounded corners */
static void gdi_draw_f2m_gradient_bar(VgaCtx hdc, int x, int y, int w, int h, int rad, const ThemePal *pal) {
    (void)hdc;
    if (!g_px || w <= 4 || h <= 2) return;
    ensure_px_ready();
    double s = vga_sc();

    double gx = (double)x * s, gy = (double)y * s, gw = (double)w * s, gh = (double)h * s;
    double hx = 0.5 * gw, hy = 0.5 * gh;
    double cx = gx + hx, cy = gy + hy;
    double rr = 0.5 * (double)rad * s;
    double min_h = (hx < hy) ? hx : hy;
    if (rr < 0.0) rr = 0.0;
    if (rr > min_h) rr = min_h;

    int x0 = (int)floor(gx) - 1; if (x0 < g_clip_x0) x0 = g_clip_x0;
    int y0 = (int)floor(gy) - 1; if (y0 < g_clip_y0) y0 = g_clip_y0;
    int x1 = (int)ceil(gx + gw) + 1; if (x1 > g_clip_x1) x1 = g_clip_x1;
    int y1 = (int)ceil(gy + gh) + 1; if (y1 > g_clip_y1) y1 = g_clip_y1;
    if (x0 >= x1 || y0 >= y1) return;

    uint32_t mid_l = blend_rgb(pal->female, pal->overlap, 0.45);
    uint32_t mid_r = blend_rgb(pal->male, pal->overlap, 0.45);

    for (int px = x0; px < x1; ++px) {
        double fx = (double)px + 0.5;
        double u = (fx - gx) / gw;
        if (u < 0.0) u = 0.0; else if (u > 1.0) u = 1.0;
        uint32_t c = (u < 0.5) ? blend_rgb(pal->female, mid_l, u * 2.0) : blend_rgb(mid_r, pal->male, (u - 0.5) * 2.0);
        uint32_t sr = c & 0xFFU, sg = (c >> 8) & 0xFFU, sb = (c >> 16) & 0xFFU;
        double qx = fabs(fx - cx) - hx + rr;
        double ox = (qx > 0.0) ? qx : 0.0;

        for (int py = y0; py < y1; ++py) {
            double fy = (double)py + 0.5;
            double qy = fabs(fy - cy) - hy + rr;
            double oy = (qy > 0.0) ? qy : 0.0;
            double m = (qx > qy) ? qx : qy;
            double d = sqrt(ox * ox + oy * oy) + ((m < 0.0) ? m : 0.0) - rr;
            if (d < 0.5) {
                double cov = 0.5 - d;
                if (cov > 1.0) cov = 1.0;
                blend_px_raw(px, py, sr, sg, sb, cov);
            }
        }
    }
}

/* Vector icons matching Adwaita symbolic set (smooth anti-aliased geometry) */
static void draw_adw_icon(VgaCtx hdc, int id, int cx, int cy, uint32_t col, uint32_t cutout_bg) {
    (void)hdc;
    double dcx = (double)cx + 0.5, dcy = (double)cy + 0.5;
    if (id == 1) { /* Overview 2x2 grid */
        gdi_round_rect(hdc, cx - 5, cy - 5, 4, 4, 2, col, col, 0);
        gdi_round_rect(hdc, cx + 1, cy - 5, 4, 4, 2, col, col, 0);
        gdi_round_rect(hdc, cx - 5, cy + 1, 4, 4, 2, col, col, 0);
        gdi_round_rect(hdc, cx + 1, cy + 1, 4, 4, 2, col, col, 0);
    } else if (id == 2) { /* Voice Coaching 5-point star */
        double sx[10], sy[10];
        for (int i = 0; i < 10; ++i) {
            double ang = -M_PI * 0.5 + (double)i * (M_PI / 5.0);
            double rad = (i % 2 == 0) ? 6.2 : 2.7;
            sx[i] = dcx + rad * cos(ang);
            sy[i] = dcy + rad * sin(ang);
        }
        gdi_fill_polygon_aa(sx, sy, 10, col, 1.0);
    } else if (id == 3) { /* Pitch wave */
        gdi_line_aa(dcx - 6.0, dcy + 1.0, dcx - 3.0, dcy - 4.0, col, 1.8, 1.0);
        gdi_line_aa(dcx - 3.0, dcy - 4.0, dcx + 1.0, dcy + 4.0, col, 1.8, 1.0);
        gdi_line_aa(dcx + 1.0, dcy + 4.0, dcx + 4.0, dcy - 3.0, col, 1.8, 1.0);
        gdi_line_aa(dcx + 4.0, dcy - 3.0, dcx + 6.0, dcy + 1.0, col, 1.8, 1.0);
    } else if (id == 4) { /* Resonance concentric rings */
        gdi_circle_f(dcx, dcy, 5.2, col, col, 0.0, 1.0);
        gdi_circle_f(dcx, dcy, 2.2, cutout_bg, cutout_bg, 0.0, 1.0);
    } else if (id == 5) { /* Details lines */
        gdi_line_aa(dcx - 5.0, dcy - 4.0, dcx + 5.0, dcy - 4.0, col, 1.8, 1.0);
        gdi_line_aa(dcx - 5.0, dcy,       dcx + 5.0, dcy,       col, 1.8, 1.0);
        gdi_line_aa(dcx - 5.0, dcy + 4.0, dcx + 2.5, dcy + 4.0, col, 1.8, 1.0);
    } else if (id == 6) { /* Play triangle */
        double px[3] = {dcx - 3.2, dcx + 5.2, dcx - 3.2};
        double py[3] = {dcy - 5.2, dcy,       dcy + 5.2};
        gdi_fill_polygon_aa(px, py, 3, col, 1.0);
    } else if (id == 7) { /* Stop square */
        gdi_round_rect(hdc, cx - 4, cy - 4, 8, 8, 3, col, col, 0);
    } else if (id == 8) { /* 8-tooth Adwaita gear */
        for (int k = 0; k < 4; ++k) {
            double ang = (double)k * (M_PI / 4.0);
            double dx = 6.6 * cos(ang), dy = 6.6 * sin(ang);
            gdi_line_aa(dcx - dx, dcy - dy, dcx + dx, dcy + dy, col, 2.2, 1.0);
        }
        gdi_circle_f(dcx, dcy, 5.0, col, col, 0.0, 1.0);
        gdi_circle_f(dcx, dcy, 2.1, cutout_bg, cutout_bg, 0.0, 1.0);
    } else if (id == 9) { /* Large curved welcome mic matching Linux GTK4 */
        gdi_round_rect(hdc, cx - 8, cy - 22, 17, 29, 17, col, col, 0);
        double ux = 0.0, uy = 0.0;
        for (int s = 0; s <= 24; ++s) {
            double ang = M_PI * (double)s / 24.0;
            double vx = dcx - 14.5 * cos(ang);
            double vy = (dcy - 2.0) + 14.5 * sin(ang);
            if (s > 0) gdi_line_aa(ux, uy, vx, vy, col, 3.2, 1.0);
            ux = vx; uy = vy;
        }
        gdi_line_aa(dcx - 14.5, dcy - 7.0, dcx - 14.5, dcy - 2.0, col, 3.2, 1.0);
        gdi_line_aa(dcx + 14.5, dcy - 7.0, dcx + 14.5, dcy - 2.0, col, 3.2, 1.0);
        gdi_line_aa(dcx, dcy + 12.5, dcx, dcy + 22.0, col, 3.2, 1.0);
        gdi_line_aa(dcx - 10.5, dcy + 22.0, dcx + 10.5, dcy + 22.0, col, 3.2, 1.0);
    } else if (id == 10) { /* Padlock (Coaching Gate) */
        double ux = 0.0, uy = 0.0;
        for (int s = 0; s <= 16; ++s) {
            double ang = M_PI * (double)s / 16.0;
            double vx = dcx - 5.2 * cos(ang);
            double vy = (dcy - 4.0) - 5.8 * sin(ang);
            if (s > 0) gdi_line_aa(ux, uy, vx, vy, col, 2.1, 1.0);
            ux = vx; uy = vy;
        }
        gdi_round_rect(hdc, cx - 8, cy - 3, 17, 13, 6, col, col, 0);
    } else if (id == 11) { /* Help info/question circle */
        gdi_circle_f(dcx, dcy, 8.2, cutout_bg, col, 1.4, 1.0);
        gdi_draw_rect_w(hdc, cx - 7, cy - 8, 15, 16, "?", g_fnt_small, col, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
    } else if (id == 12) { /* Export tray + upward arrow */
        gdi_line_aa(dcx - 5.5, dcy + 1.5, dcx - 5.5, dcy + 5.5, col, 1.7, 1.0);
        gdi_line_aa(dcx - 5.5, dcy + 5.5, dcx + 5.5, dcy + 5.5, col, 1.7, 1.0);
        gdi_line_aa(dcx + 5.5, dcy + 5.5, dcx + 5.5, dcy + 1.5, col, 1.7, 1.0);
        gdi_line_aa(dcx, dcy + 2.5, dcx, dcy - 5.5, col, 1.7, 1.0);
        gdi_line_aa(dcx - 3.2, dcy - 2.3, dcx, dcy - 5.5, col, 1.7, 1.0);
        gdi_line_aa(dcx + 3.2, dcy - 2.3, dcx, dcy - 5.5, col, 1.7, 1.0);
    } else if (id == 13) { /* Audio waveform bars */
        gdi_line_aa(dcx - 5.0, dcy - 2.0, dcx - 5.0, dcy + 2.0, col, 2.0, 1.0);
        gdi_line_aa(dcx - 1.7, dcy - 5.2, dcx - 1.7, dcy + 5.2, col, 2.0, 1.0);
        gdi_line_aa(dcx + 1.7, dcy - 3.5, dcx + 1.7, dcy + 3.5, col, 2.0, 1.0);
        gdi_line_aa(dcx + 5.0, dcy - 5.5, dcx + 5.0, dcy + 5.5, col, 2.0, 1.0);
    } else if (id == 14) { /* Image card chart frame */
        gdi_round_rect(hdc, cx - 6, cy - 5, 13, 11, 3, cutout_bg, col, 1);
        gdi_line_aa(dcx - 4.0, dcy + 3.0, dcx - 1.0, dcy - 1.0, col, 1.6, 1.0);
        gdi_line_aa(dcx - 1.0, dcy - 1.0, dcx + 1.5, dcy + 1.5, col, 1.6, 1.0);
        gdi_line_aa(dcx + 1.5, dcy + 1.5, dcx + 4.0, dcy - 2.0, col, 1.6, 1.0);
    } else if (id == 15) { /* Document report */
        gdi_round_rect(hdc, cx - 5, cy - 6, 11, 13, 3, cutout_bg, col, 1);
        gdi_line_aa(dcx - 3.0, dcy - 2.5, dcx + 3.0, dcy - 2.5, col, 1.4, 1.0);
        gdi_line_aa(dcx - 3.0, dcy + 0.5, dcx + 3.0, dcy + 0.5, col, 1.4, 1.0);
        gdi_line_aa(dcx - 3.0, dcy + 3.5, dcx + 1.0, dcy + 3.5, col, 1.4, 1.0);
    } else if (id == 16) { /* Close X cross */
        gdi_line_aa(dcx - 4.2, dcy - 4.2, dcx + 4.2, dcy + 4.2, col, 1.8, 1.0);
        gdi_line_aa(dcx - 4.2, dcy + 4.2, dcx + 4.2, dcy - 4.2, col, 1.8, 1.0);
    } else if (id == 17) { /* Sun icon (switch to Light mode) */
        for (int k = 0; k < 8; ++k) {
            double ang = (double)k * (M_PI / 4.0);
            double c = cos(ang), s = sin(ang);
            gdi_line_aa(dcx + 5.0 * c, dcy + 5.0 * s, dcx + 7.4 * c, dcy + 7.4 * s, col, 1.7, 1.0);
        }
        gdi_circle_f(dcx, dcy, 3.4, col, col, 0.0, 1.0);
    } else if (id == 18) { /* Crescent Moon icon (switch to Dark mode) */
        gdi_circle_f(dcx - 0.5, dcy + 0.3, 6.2, col, col, 0.0, 1.0);
        gdi_circle_f(dcx + 2.4, dcy - 2.2, 5.2, cutout_bg, cutout_bg, 0.0, 1.0);
    }
}

static inline double vga_ic_clamp01(double v) {
    return (v < 0.0) ? 0.0 : ((v > 1.0) ? 1.0 : v);
}

static inline void vga_ic_add_glow(double *r, double *g, double *b, double sr, double sg, double sb, double a) {
    a = vga_ic_clamp01(a);
    *r = 255.0 - (255.0 - *r) * (1.0 - (sr / 255.0) * a);
    *g = 255.0 - (255.0 - *g) * (1.0 - (sg / 255.0) * a);
    *b = 255.0 - (255.0 - *b) * (1.0 - (sb / 255.0) * a);
}

static inline void vga_ic_blend(double *r, double *g, double *b, double sr, double sg, double sb, double a) {
    a = vga_ic_clamp01(a);
    double ia = 1.0 - a;
    *r = *r * ia + sr * a;
    *g = *g * ia + sg * a;
    *b = *b * ia + sb * a;
}

static inline double vga_ic_sd_rrect(double px, double py, double cx, double cy, double hx, double hy, double rad) {
    double qx = fabs(px - cx) - hx + rad;
    double qy = fabs(py - cy) - hy + rad;
    double ox = (qx > 0.0) ? qx : 0.0;
    double oy = (qy > 0.0) ? qy : 0.0;
    double mx = (qx > qy) ? qx : qy;
    return sqrt(ox * ox + oy * oy) + ((mx < 0.0) ? mx : 0.0) - rad;
}

static const uint32_t *vga_get_studio_icon_argb(int phys_sz) {
    static int      s_sz[8]  = {0};
    static uint32_t *s_buf[8] = {NULL};
    static int      s_next   = 0;
    if (phys_sz < 12) phys_sz = 12;
    if (phys_sz > 256) phys_sz = 256;
    for (int i = 0; i < 8; ++i) {
        if (s_sz[i] == phys_sz && s_buf[i] != NULL) return s_buf[i];
    }

    uint32_t *out = (uint32_t *)calloc((size_t)phys_sz * (size_t)phys_sz, sizeof(uint32_t));
    if (!out) return NULL;

    const int show_arcs = (phys_sz >= 26) ? 1 : 0;
    static const double bars_arc[5][11] = {
        {18.6, 2.20,  6.8, 255,154,212, 236, 64,150, 255, 77},
        {25.3, 2.20, 13.4, 245,182,255, 168, 85,247, 192,110},
        {32.0, 2.45, 19.2, 245,255,252,  45,212,191,  89,232},
        {38.7, 2.20, 13.4, 172,220,255,  99,102,241,  96,165},
        {45.4, 2.20,  6.8, 132,216,255,  37,104,238,  56,189}
    };
    static const double bars_g_b[5] = {166.0, 255.0, 198.0, 250.0, 248.0};
    static const double bars_sm_x[5] = {14.0, 23.0, 32.0, 41.0, 50.0};
    static const double bars_sm_hw[5] = {2.15, 2.15, 2.35, 2.15, 2.15};
    static const double bars_sm_hh[5] = {7.5, 14.5, 20.5, 14.5, 7.5};

    const int ss = (phys_sz <= 40) ? 3 : 2;
    const double inv_ss2 = 1.0 / (double)(ss * ss);
    const double px_scale = (double)(phys_sz * ss) / 64.0;
    const double aa = 0.85 / px_scale;
    const double half_ang = 0.52;
    const double sc_x = cos(half_ang), sc_y = sin(half_ang);

    for (int py = 0; py < phys_sz; ++py) {
        for (int px = 0; px < phys_sz; ++px) {
            double acc_r = 0.0, acc_g = 0.0, acc_b = 0.0, acc_a = 0.0;
            for (int sy = 0; sy < ss; ++sy) {
                double y = ((double)(py * ss + sy) + 0.5) / px_scale;
                for (int sx = 0; sx < ss; ++sx) {
                    double x = ((double)(px * ss + sx) + 0.5) / px_scale;
                    double d_outer = vga_ic_sd_rrect(x, y, 32.0, 32.0, 29.8, 29.8, 15.0);
                    double cov = vga_ic_clamp01(0.5 - d_outer / (2.0 * aa));
                    if (cov <= 0.001) continue;

                    double vy = vga_ic_clamp01(y / 64.0);
                    double cr = 22.0 + (10.0 - 22.0) * vy;
                    double cg = 26.0 + (12.0 - 26.0) * vy;
                    double cb = 46.0 + (22.0 - 46.0) * vy;

                    double dp = 1.0 - vga_ic_clamp01(sqrt((x - 11.5) * (x - 11.5) + (y - 13.0) * (y - 13.0)) / 43.0);
                    double db_rad = 1.0 - vga_ic_clamp01(sqrt((x - 52.5) * (x - 52.5) + (y - 51.0) * (y - 51.0)) / 43.0);
                    double dc = 1.0 - vga_ic_clamp01(sqrt((x - 32.0) * (x - 32.0) + (y - 32.0) * (y - 32.0)) / 26.0);
                    vga_ic_add_glow(&cr, &cg, &cb, 255.0, 72.0, 160.0, dp * dp * 0.64);
                    vga_ic_add_glow(&cr, &cg, &cb, 48.0, 164.0, 255.0, db_rad * db_rad * 0.64);
                    vga_ic_add_glow(&cr, &cg, &cb, 139.0, 110.0, 255.0, dc * dc * 0.24);

                    double d_ring = fabs(sqrt((x - 32.0) * (x - 32.0) + (y - 32.0) * (y - 32.0)) - 24.4);
                    if (d_ring < 1.0) {
                        vga_ic_add_glow(&cr, &cg, &cb, 220.0, 232.0, 255.0, (1.0 - d_ring) * 0.08);
                    }

                    if (show_arcs) {
                        for (int s_idx = 0; s_idx < 2; ++s_idx) {
                            double side = (s_idx == 0) ? -1.0 : 1.0;
                            double dx = (x - 32.0) * side;
                            double dy = fabs(y - 32.0);
                            double ang = atan2(dy, dx);
                            double u_arc, d_arc;
                            if (ang <= half_ang) {
                                u_arc = ang / half_ang;
                                double ht = 1.30 * (1.0 - 0.38 * u_arc * u_arc);
                                d_arc = fabs(sqrt(dx * dx + dy * dy) - 24.4) - ht;
                            } else {
                                u_arc = 1.0;
                                double ht = 1.30 * 0.62;
                                double ex = dx - 24.4 * sc_x, ey = dy - 24.4 * sc_y;
                                d_arc = sqrt(ex * ex + ey * ey) - ht;
                            }
                            if (d_arc < 5.5) {
                                double u2 = u_arc * u_arc;
                                double aglow = exp(-((d_arc > 0.0) ? d_arc : 0.0) * 0.62) * 0.26 * (1.0 - 0.35 * u2);
                                double acov = vga_ic_clamp01(0.5 - d_arc / (2.0 * aa)) * (1.0 - 0.12 * u2);
                                if (s_idx == 0) {
                                    vga_ic_add_glow(&cr, &cg, &cb, 255.0, 77.0, 166.0, aglow);
                                    if (acov > 0.0) {
                                        double ar = 255.0 + (246.0 - 255.0) * u2;
                                        double ag = 192.0 + (88.0 - 192.0) * u2;
                                        double ab = 228.0 + (170.0 - 228.0) * u2;
                                        vga_ic_blend(&cr, &cg, &cb, ar, ag, ab, acov);
                                    }
                                } else {
                                    vga_ic_add_glow(&cr, &cg, &cb, 56.0, 189.0, 248.0, aglow);
                                    if (acov > 0.0) {
                                        double ar = 188.0 + (52.0 - 188.0) * u2;
                                        double ag = 234.0 + (164.0 - 234.0) * u2;
                                        double ab = 255.0;
                                        vga_ic_blend(&cr, &cg, &cb, ar, ag, ab, acov);
                                    }
                                }
                            }
                        }
                    }

                    for (int i = 0; i < 5; ++i) {
                        double bx  = show_arcs ? bars_arc[i][0] : bars_sm_x[i];
                        double bhw = show_arcs ? bars_arc[i][1] : bars_sm_hw[i];
                        double bhh = show_arcs ? bars_arc[i][2] : bars_sm_hh[i];
                        double db = vga_ic_sd_rrect(x, y, bx, 32.0, bhw, bhh, bhw);
                        if (db < 6.5) {
                            double bglow = exp(-((db > 0.0) ? db : 0.0) * 0.55) * 0.28;
                            vga_ic_add_glow(&cr, &cg, &cb, bars_arc[i][9], bars_arc[i][10], bars_g_b[i], bglow);
                            double bcov = vga_ic_clamp01(0.5 - db / (2.0 * aa));
                            if (bcov > 0.0) {
                                double bt = vga_ic_clamp01((y - (32.0 - bhh)) / (2.0 * bhh));
                                double br = bars_arc[i][3] + (bars_arc[i][6] - bars_arc[i][3]) * bt;
                                double bg = bars_arc[i][4] + (bars_arc[i][7] - bars_arc[i][4]) * bt;
                                double bb = bars_arc[i][5] + (bars_arc[i][8] - bars_arc[i][5]) * bt;
                                double gleam = (1.0 - vga_ic_clamp01(bt / 0.35)) * (1.0 - vga_ic_clamp01(fabs(x - bx) / bhw) * 0.5) * 0.28;
                                vga_ic_blend(&br, &bg, &bb, 255.0, 255.0, 255.0, gleam);
                                vga_ic_blend(&cr, &cg, &cb, br, bg, bb, bcov);
                            }
                        }
                    }

                    double bw_half = (phys_sz >= 32) ? 0.72 : 1.15;
                    double d_rim = fabs(d_outer + bw_half) - bw_half;
                    double rim_cov = vga_ic_clamp01(0.5 - d_rim / (2.0 * aa));
                    if (rim_cov > 0.0) {
                        double gt = vga_ic_clamp01(((x - 3.0) + (y - 3.0) * 0.85) / 106.0);
                        double rr, rg, rb;
                        if (gt < 0.5) {
                            double u = gt * 2.0;
                            rr = 252.0 + (148.0 - 252.0) * u;
                            rg = 96.0  + (112.0 - 96.0)  * u;
                            rb = 174.0 + (255.0 - 174.0) * u;
                        } else {
                            double u = (gt - 0.5) * 2.0;
                            rr = 148.0 + (62.0 - 148.0)  * u;
                            rg = 112.0 + (182.0 - 112.0) * u;
                            rb = 255.0;
                        }
                        double top_spec = (1.0 - vga_ic_clamp01((y - 2.2) / 12.0)) * 0.38;
                        vga_ic_blend(&rr, &rg, &rb, 255.0, 255.0, 255.0, top_spec);
                        vga_ic_blend(&cr, &cg, &cb, rr, rg, rb, rim_cov * 0.88);
                    }

                    acc_r += cr * cov;
                    acc_g += cg * cov;
                    acc_b += cb * cov;
                    acc_a += cov;
                }
            }
            if (acc_a > 0.002) {
                uint32_t sr = (uint32_t)(acc_r / acc_a + 0.5); if (sr > 255U) sr = 255U;
                uint32_t sg = (uint32_t)(acc_g / acc_a + 0.5); if (sg > 255U) sg = 255U;
                uint32_t sb = (uint32_t)(acc_b / acc_a + 0.5); if (sb > 255U) sb = 255U;
                uint32_t sa = (uint32_t)(acc_a * inv_ss2 * 255.0 + 0.5); if (sa > 255U) sa = 255U;
                out[py * phys_sz + px] = (sa << 24) | (sr << 16) | (sg << 8) | sb;
            }
        }
    }

    int slot = s_next & 7;
    s_next++;
    if (s_buf[slot]) free(s_buf[slot]);
    s_buf[slot] = out;
    s_sz[slot] = phys_sz;
    return out;
}

static void draw_app_icon_badge(VgaCtx hdc, int x, int y, int sz, const ThemePal *pal) {
    (void)hdc; (void)pal;
    if (!g_px || sz <= 4) return;
    ensure_px_ready();
    int px0 = vga_sx((double)x);
    int py0 = vga_sx((double)y);
    int psz = vga_sx((double)sz);
    if (psz < 12) psz = 12;
    const uint32_t *ibuf = vga_get_studio_icon_argb(psz);
    if (!ibuf) return;
    for (int iy = 0; iy < psz; ++iy) {
        int dy = py0 + iy;
        if (dy < g_clip_y0 || dy >= g_clip_y1) continue;
        const uint32_t *srow = ibuf + iy * psz;
        for (int ix = 0; ix < psz; ++ix) {
            int dx = px0 + ix;
            if (dx < g_clip_x0 || dx >= g_clip_x1) continue;
            uint32_t p = srow[ix];
            uint32_t sa = (p >> 24) & 0xFFU;
            if (sa == 0U) continue;
            blend_px_raw(dx, dy, (p >> 16) & 0xFFU, (p >> 8) & 0xFFU, p & 0xFFU, (double)sa / 255.0);
        }
    }
}

/* -------------------------------------------------------------------------
   Hit-Test & Action System
   ------------------------------------------------------------------------- */
enum {
    ACT_NONE = 0,
    ACT_WIN_MIN,
    ACT_WIN_MAX,
    ACT_WIN_CLOSE,
    ACT_OPEN_FILE,
    ACT_GO_LIVE,
    ACT_PLAY_TOGGLE,
    ACT_TOGGLE_EXPORT_MENU,
    ACT_CLOSE_EXPORT_MENU,
    ACT_EXPORT_AUDIO,
    ACT_EXPORT_IMAGE,
    ACT_EXPORT_MD,
    ACT_EXPORT_JSON,
    ACT_DISMISS_TOAST,
    ACT_OPEN_SETTINGS,
    ACT_CLOSE_SETTINGS,
    ACT_OPEN_HELP,
    ACT_CLOSE_HELP,
    ACT_TOGGLE_PROMPT_MENU,
    ACT_CLOSE_PROMPT_MENU,
    ACT_TAB_SELECT,     /* param = 0..4 */
    ACT_ID_SELECT,      /* param = 0 (unset), 1 (female), 2 (male), 3 (nonbinary) */
    ACT_LIVE_START,
    ACT_LIVE_STOP,
    ACT_LIVE_BACK,
    ACT_LIVE_PROMPT,    /* param = 0..3 */
    ACT_COPY_REPORT,
    ACT_SET_LANG,       /* param = 0 (en), 1 (de) */
    ACT_SET_THEME,      /* param = 0 (dark), 1 (light) */
    ACT_SET_EXPL,       /* param = 0 (combined), 1 (beginner), 2 (expert) */
    ACT_SET_MIC_PREV,
    ACT_SET_MIC_NEXT,
    ACT_SET_OUT_PREV,
    ACT_SET_OUT_NEXT,
    ACT_SET_BOOST,
    ACT_SET_REFRESH_DEV,
    ACT_SET_AUTOSTOP,   /* param = 0, 10, 15, 30, 60 */
    ACT_SET_GATE,       /* param = 0 (low/quiet), 1 (norm), 2 (high/noisy) */
    ACT_SET_SCALE,      /* param = 100, 115, 125, 150, 175 */
    ACT_PRACTICE_LIVE,
    ACT_CYCLE_EXPL,
    ACT_DISMISS_DRILL,
    ACT_RESET_SETTINGS,
    ACT_OPEN_ONBOARDING,
    ACT_CLOSE_ONBOARDING,
    ACT_ONB_PICK,       /* param = 1 (female), 2 (male), 3 (nonbinary) */
    ACT_TOGGLE_ONB_LANG_MENU,
    ACT_CLOSE_ONB_LANG_MENU,
    ACT_SEEK_PITCH_PLOT,
    ACT_SEEK_TRANSPORT,
    ACT_SEEK_SEGMENT    /* param = segment index 0..n_segments-1 */
};

typedef struct {
    int x, y, w, h;
    int act;
    int param;
    int in_header;
} HitRect;

#define MAX_HITS 512
static HitRect g_hits[MAX_HITS];
static int g_n_hits = 0;
static int g_hover_idx = -1;
static int g_down_idx = -1;
static int g_mouse_x = -1, g_mouse_y = -1;
static int g_client_w = 1220, g_client_h = 880;
static int g_export_btn_x = 860, g_export_btn_w = 104;
static int g_prompt_btn_y = 60;
#ifndef VGA_ONB_LANG_MENU_DECLARED
static int g_show_onb_lang_menu = 0;
#endif
static int g_onb_lang_x = 60, g_onb_lang_y = 60;
static int g_pitch_plot_x = 0, g_pitch_plot_w = 1;
static double g_pitch_plot_tmax = 1.0;
static int g_seekbar_x = 0, g_seekbar_w = 1;
static int g_scrub_act = 0;
static double g_last_seek_cmd_ms = 0.0;
#ifndef VGA_PLAY_SEEK_STATE_DECLARED
static volatile double g_play_pos_s = 0.0;
static volatile double g_play_anchor_pos_s = 0.0;
static volatile double g_play_anchor_ms = 0.0;
static volatile int g_play_seek_gen = 0;
static volatile int g_play_sample_idx = 0;
#endif

static inline double vga_play_total_dur_s(void) {
    if (g_play_n > 0 && g_play_sr > 0) return (double)g_play_n / (double)g_play_sr;
    if (g_has_result && g_res.analyzed_duration_s > 0.05) return g_res.analyzed_duration_s;
    return 0.0;
}

static inline double vga_get_play_pos_s(void) {
    double tot = vga_play_total_dur_s();
    if (tot <= 0.0) return 0.0;
    if (g_playing && g_play_anchor_ms > 0.0) {
        double el = g_play_anchor_pos_s + (vga_now_ms() - g_play_anchor_ms) * 0.001;
        return vga_clamp(el, 0.0, tot);
    }
    return vga_clamp(g_play_pos_s, 0.0, tot);
}

static inline void fmt_mm_ss_tenths(double sec, char *out, size_t cap) {
    if (sec < 0.0 || !isfinite(sec)) sec = 0.0;
    int mins = (int)(sec / 60.0);
    double rem = sec - (double)(mins * 60);
    if (rem < 0.0) rem = 0.0;
    snprintf(out, cap, "%d:%04.1f", mins, rem);
}
static double g_modal_scroll_y = 0.0, g_modal_scroll_max = 0.0;
static int g_hit_clip_on = 0, g_hit_clip_y0 = 0, g_hit_clip_y1 = 0;

static void clear_hits(void) { g_n_hits = 0; g_hit_clip_on = 0; }

static int add_hit(int x, int y, int w, int h, int act, int param, int in_header) {
    if (g_n_hits >= MAX_HITS) return -1;
    if (g_hit_clip_on && !in_header) {
        int y0 = (y > g_hit_clip_y0) ? y : g_hit_clip_y0;
        int y1 = (y + h < g_hit_clip_y1) ? (y + h) : g_hit_clip_y1;
        if (y1 <= y0) return -1;
        y = y0;
        h = y1 - y0;
    }
    int idx = g_n_hits++;
    g_hits[idx].x = x; g_hits[idx].y = y; g_hits[idx].w = w; g_hits[idx].h = h;
    g_hits[idx].act = act; g_hits[idx].param = param; g_hits[idx].in_header = in_header;
    return idx;
}

static int find_hit_at(int mx, int my) {
    for (int i = g_n_hits - 1; i >= 0; --i) {
        const HitRect *r = &g_hits[i];
        if (!vga_modal_active() && !r->in_header && my < g_header_h) continue;
        if (mx >= r->x && mx < r->x + r->w && my >= r->y && my < r->y + r->h) return i;
    }
    return -1;
}

static void draw_btn(
    VgaCtx hdc, int x, int y, int w, int h, int rad, const char *label, int icon_id,
    uint32_t bg, uint32_t bg_hov, uint32_t border, int bw, uint32_t txt_col,
    VgaFont fnt, int act, int param, int in_header, int enabled
) {
    int idx = enabled ? add_hit(x, y, w, h, act, param, in_header) : -1;
    int hov = (idx >= 0 && g_hover_idx == idx);
    int pressed = (idx >= 0 && g_down_idx == idx && hov);
    uint32_t fill = pressed ? blend_rgb(bg_hov, rgb(0, 0, 0), 0.16) : (hov ? bg_hov : bg);
    int dy = pressed ? 1 : 0;
    uint32_t top_c = enabled ? blend_rgb(fill, rgb(255, 255, 255), 0.06) : fill;
    uint32_t bot_c = enabled ? blend_rgb(fill, rgb(0, 0, 0), 0.07) : fill;
    gdi_round_rect_grad(hdc, x, y + dy, w, h, rad, top_c, bot_c, border, bw, -1);
    if (icon_id > 0 && (!label || !label[0])) {
        draw_adw_icon(hdc, icon_id, x + w / 2, y + dy + h / 2, txt_col, fill);
    } else if (icon_id > 0) {
        draw_adw_icon(hdc, icon_id, x + 13, y + dy + h / 2, txt_col, fill);
        gdi_draw_rect_w(hdc, x + 22, y + dy, w - 27, h, label, fnt, txt_col, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    } else {
        gdi_draw_rect_w(hdc, x + 8, y + dy, w - 16, h, label, fnt, txt_col, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    }
}

/* -------------------------------------------------------------------------
   Interactive Charts Matching Linux Cairo Canvas Drawings 1:1
   ------------------------------------------------------------------------- */
static inline int any_modal_open(void) {
    return g_show_settings || g_show_help || g_show_prompt_menu || g_show_export_menu || g_show_onboarding || g_show_onb_lang_menu;
}

static void draw_tooltip_card(VgaCtx hdc, int ax, int ay, int cw, int ch, const char *l1, const char *l2, const ThemePal *pal) {
    int w1 = gdi_measure_text_w(hdc, l1 ? l1 : "", g_fnt_small);
    int w2 = (l2 && l2[0]) ? gdi_measure_text_w(hdc, l2, g_fnt_small) : 0;
    int bw = ((w1 > w2) ? w1 : w2) + 24;
    if (bw < 165) bw = 165;
    int bh = (l2 && l2[0]) ? 44 : 28;
    int bx = ax + 12;
    if (bx + bw > cw - 8) bx = ax - bw - 12;
    if (bx < 8) bx = 8;
    int by = ay - bh / 2;
    if (by < 8) by = 8;
    if (by + bh > ch - 8) by = ch - bh - 8;
    gdi_round_rect(hdc, bx, by, bw, bh, 8, pal->card_bg, pal->mint, 1);
    gdi_text_w(hdc, bx + 10, by + 6, l1, g_fnt_small, pal->text);
    if (l2 && l2[0]) gdi_text_w(hdc, bx + 10, by + 23, l2, g_fnt_small, pal->muted);
}

static void draw_pitch_timeline(VgaCtx hdc, int x, int y, int w, int h, const VgaResult *r, const ThemePal *pal, int li) {
    int dark_pt = (strcmp(g_theme, "dark") == 0);
    gdi_elevated_card(hdc, x, y, w, h, 12, pal->chart_bg, pal->card_border, 1);
    gdi_radial_glow_in_rrect(x, y, w, h, 12, 1, x + 90, y + 32, 180, pal->female_glow, dark_pt ? 0.08 : 0.11);
    gdi_radial_glow_in_rrect(x, y, w, h, 12, 1, x + w - 90, y + h - 24, 180, pal->male_glow, dark_pt ? 0.08 : 0.11);
    int ml = 60, mr = 24, mt = 34, mb = 32;
    int pw = w - ml - mr, ph = h - mt - mb;
    int px0 = x + ml, py0 = y + mt;
    if (pw < 40 || ph < 40) return;

    double f_lo = 60.0, f_hi = 340.0;
    double curve_end = (r->n_pitch_curve > 0) ? r->pitch_curve[r->n_pitch_curve - 1].t : 0.0;
    double t_max = (r->analyzed_duration_s > curve_end) ? r->analyzed_duration_s : curve_end;
    if (!g_painting_export && vga_play_total_dur_s() > t_max) t_max = vga_play_total_dur_s();
    if (t_max < 0.5) t_max = 0.5;

    if (!g_painting_export) {
        g_pitch_plot_x = px0;
        g_pitch_plot_w = pw;
        g_pitch_plot_tmax = t_max;
        add_hit(px0, py0, pw, ph, ACT_SEEK_PITCH_PLOT, 0, 0);
    }

    /* 3 shaded frequency bands (alpha-blended so studio gradient & radiance shine through) */
    const struct { double lo, hi; uint32_t col, fg; double al; int k; } bands[3] = {
        {85.0,  150.0, pal->male,    pal->male,    dark_pt ? 0.13 : 0.11, U_BAND_M},
        {150.0, 175.0, pal->overlap, pal->overlap, dark_pt ? 0.13 : 0.12, U_BAND_N},
        {175.0, 260.0, pal->female,  pal->female,  dark_pt ? 0.13 : 0.11, U_BAND_F}
    };
    for (int b = 0; b < 3; ++b) {
        int y1 = py0 + (int)(ph * (1.0 - (bands[b].hi - f_lo) / (f_hi - f_lo)));
        int y2 = py0 + (int)(ph * (1.0 - (bands[b].lo - f_lo) / (f_hi - f_lo)));
        gdi_fill_rect_alpha(hdc, px0, y1, pw, y2 - y1, bands[b].col, bands[b].al);
        gdi_text_w(hdc, px0 + 8, y1 + 4, vga_ui(li, bands[b].k), g_fnt_small, bands[b].fg);
    }

    /* Subtle P25-P75 interquartile comfort zone band */
    if (r->f0_p25 >= f_lo && r->f0_p75 <= f_hi && r->f0_p75 > r->f0_p25 + 2.0) {
        int y_q3 = py0 + (int)(ph * (1.0 - (r->f0_p75 - f_lo) / (f_hi - f_lo)));
        int y_q1 = py0 + (int)(ph * (1.0 - (r->f0_p25 - f_lo) / (f_hi - f_lo)));
        if (y_q1 > y_q3) {
            gdi_fill_rect_alpha(hdc, px0, y_q3, pw, y_q1 - y_q3, pal->primary_bg, dark_pt ? 0.09 : 0.08);
        }
    }

    const int fgrids[7] = {80, 120, 160, 200, 240, 280, 320};
    for (int i = 0; i < 7; ++i) {
        int yg = py0 + (int)(ph * (1.0 - ((double)fgrids[i] - f_lo) / (f_hi - f_lo)));
        gdi_line(hdc, px0, yg, px0 + pw, yg, pal->grid, 1);
        char buf[16]; snprintf(buf, sizeof(buf), "%d Hz", fgrids[i]);
        gdi_text_w(hdc, x + 8, yg - 7, buf, g_fnt_small, pal->muted);
    }
    double t_step = (t_max <= 16.0) ? 1.0 : ((t_max <= 35.0) ? 2.0 : 5.0);
    for (double tc = 0.0; tc <= t_max + 0.01; tc += t_step) {
        int xt = px0 + (int)(pw * (tc / t_max));
        gdi_line(hdc, xt, py0, xt, py0 + ph, pal->grid, 1);
        char buf[16]; snprintf(buf, sizeof(buf), "%.0fs", tc);
        gdi_text_w(hdc, xt - 8, py0 + ph + 6, buf, g_fnt_small, pal->muted);
    }

    /* Translucent played-region wash: preserves 100% of pitch bands, labels, IQR zone & grid lines */
    double play_s = (!g_painting_export && g_play_n > 0) ? vga_get_play_pos_s() : 0.0;
    int show_playhead = (!g_painting_export && g_play_n > 0 && (g_playing || play_s > 0.015));
    int play_x = px0 + (int)(vga_clamp(play_s / t_max, 0.0, 1.0) * (double)pw);
    if (show_playhead && play_x > px0 + 1) {
        gdi_fill_rect_alpha(hdc, px0, py0, play_x - px0, ph, pal->mint, dark_pt ? 0.055 : 0.075);
        int trail_w = (play_x - px0 < 20) ? (play_x - px0) : 20;
        if (trail_w > 2) {
            gdi_fill_rect_alpha(hdc, play_x - trail_w, py0, trail_w, ph, pal->mint, dark_pt ? 0.050 : 0.065);
        }
    }

    /* Smooth speech loudness silhouette along bottom */
    double max_r = 0.05;
    for (int i = 0; i < r->n_pitch_curve; ++i) {
        if (r->pitch_curve[i].rms > max_r) max_r = r->pitch_curve[i].rms;
    }
    uint32_t env_col = blend_rgb(pal->chart_bg, pal->mint, 0.34);
    uint32_t env_top = blend_rgb(pal->chart_bg, pal->mint, 0.58);
    int step_pts = (r->n_pitch_curve > pw / 2) ? (r->n_pitch_curve / (pw / 2 > 1 ? pw / 2 : 1)) : 1;
    if (step_pts < 1) step_pts = 1;
    double prev_ex = -1.0, prev_ey = (double)(py0 + ph);
    for (int i = 0; i < r->n_pitch_curve; i += step_pts) {
        double rx = (double)px0 + (double)pw * (r->pitch_curve[i].t / t_max);
        double eh = (r->pitch_curve[i].rms / max_r) * ((double)ph * 0.21);
        double ey = (double)(py0 + ph) - eh;
        if (eh > 0.8) gdi_line_aa(rx, (double)(py0 + ph), rx, ey, env_col, 2.6, 0.85);
        if (prev_ex >= 0.0 && eh > 0.8) gdi_line_aa(prev_ex, prev_ey, rx, ey, env_top, 1.3, 0.70);
        prev_ex = rx; prev_ey = ey;
    }

    /* Dual-pass Glowing Anti-Aliased Pitch Contour (soft halo + crisp core) */
    int hv_in = !g_painting_export && !any_modal_open() &&
                (g_mouse_x >= px0 && g_mouse_x <= px0 + pw && g_mouse_y >= py0 && g_mouse_y <= py0 + ph);
    for (int pass = 0; pass < 2; ++pass) {
        int pv = 0;
        double lx = 0.0, ly = 0.0, pt_t = 0.0, pt_f = 0.0;
        double lw = (pass == 0) ? 5.2 : 2.4;
        double la = (pass == 0) ? 0.20 : 0.98;
        for (int i = 0; i < r->n_pitch_curve; ++i) {
            double f0 = r->pitch_curve[i].f0, t = r->pitch_curve[i].t;
            if (f0 < f_lo || f0 > f_hi) { pv = 0; continue; }
            double px = (double)px0 + (double)pw * (t / t_max);
            double py = (double)py0 + (double)ph * (1.0 - (f0 - f_lo) / (f_hi - f_lo));
            uint32_t col = (f0 >= 170.0) ? pal->female : ((f0 <= 150.0) ? pal->male : pal->overlap);
            if (pv && (t - pt_t) <= 0.045 && fabs(f0 - pt_f) < 60.0) {
                gdi_line_aa(lx, ly, px, py, col, lw, la);
            } else if (pass == 1) {
                gdi_circle_f(px, py, 2.2, col, col, 0.0, 0.96);
            }
            lx = px; ly = py; pt_t = t; pt_f = f0; pv = 1;
        }
    }

    /* Dashed median reference line + crisp translucent label pill */
    if (r->f0_median >= f_lo && r->f0_median <= f_hi) {
        int ym = py0 + (int)(ph * (1.0 - (r->f0_median - f_lo) / (f_hi - f_lo)));
        gdi_dashed_line(hdc, px0, ym, px0 + pw, ym, pal->text);
        char note[16], mlbl[80];
        vga_hz_to_note(r->f0_median, note, sizeof(note));
        snprintf(mlbl, sizeof(mlbl), "%s: %.1f Hz (%s)", vga_ui(li, U_YOUR_MEDIAN), r->f0_median, note);
        int mw_lbl = gdi_measure_text_w(hdc, mlbl, g_fnt_small) + 16;
        if (mw_lbl < 110) mw_lbl = 110;
        if (mw_lbl > pw - 20) mw_lbl = pw - 20;
        int mx_lbl = px0 + pw - mw_lbl - 6;
        int my_lbl = (ym - 22 >= py0 + 2) ? (ym - 22) : (ym + 4);
        gdi_round_rect(hdc, mx_lbl, my_lbl, mw_lbl, 19, 14, blend_rgb(pal->card_bg, pal->chart_bg, 0.25), pal->card_border, 1);
        gdi_draw_rect_w(hdc, mx_lbl + 6, my_lbl, mw_lbl - 12, 19, mlbl, g_fnt_small, pal->text, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
    }

    /* Chart title + interactive click-to-seek hint */
    gdi_text_w(hdc, px0, y + 9, vga_ui(li, U_CHART_PITCH_T), g_fnt_title, pal->text);
    if (!g_painting_export && pw >= 420) {
        gdi_draw_rect_w(hdc, px0 + pw / 2 - 20, y + 10, pw / 2 + 20, 18,
                        vga_desk_str(li, DS_CLICK_TIMELINE_HINT), g_fnt_small, pal->muted, DT_RIGHT | DT_SINGLELINE | DT_END_ELLIPSIS);
    }

    /* Live / Seeked Audio Playhead Overlay */
    if (show_playhead) {
        double pxf = (double)px0 + vga_clamp(play_s / t_max, 0.0, 1.0) * (double)pw;
        gdi_line_aa(pxf, (double)py0, pxf, (double)(py0 + ph), pal->mint, 5.5, 0.24);
        gdi_line_aa(pxf, (double)py0, pxf, (double)(py0 + ph), pal->needle, 2.0, 0.96);

        /* Highlight voiced F0 dot at current playhead position */
        double cur_f0 = -1.0;
        double best_dt = 0.035;
        for (int i = 0; i < r->n_pitch_curve; ++i) {
            double dt = fabs(r->pitch_curve[i].t - play_s);
            if (dt < best_dt) {
                best_dt = dt;
                cur_f0 = r->pitch_curve[i].f0;
            }
        }
        if (cur_f0 >= f_lo && cur_f0 <= f_hi) {
            double pyf = (double)py0 + (double)ph * (1.0 - (cur_f0 - f_lo) / (f_hi - f_lo));
            uint32_t dcol = (cur_f0 >= 170.0) ? pal->female : ((cur_f0 <= 150.0) ? pal->male : pal->overlap);
            gdi_circle_f(pxf, pyf, 7.5, dcol, dcol, 0.0, 0.34);
            gdi_circle_f(pxf, pyf, 4.2, pal->needle, dcol, 2.0, 1.0);
        }

        char ph_lbl[48];
        if (cur_f0 >= f_lo && cur_f0 <= f_hi) {
            snprintf(ph_lbl, sizeof(ph_lbl), "%s %.2fs · %.0f Hz", g_playing ? "▶" : "⏸", play_s, cur_f0);
        } else {
            snprintf(ph_lbl, sizeof(ph_lbl), "%s %.2fs", g_playing ? "▶" : "⏸", play_s);
        }
        int plw = gdi_measure_text_w(hdc, ph_lbl, g_fnt_small) + 18;
        if (plw < 68) plw = 68;
        int plx = (int)pxf - plw / 2;
        if (plx < px0) plx = px0;
        if (plx + plw > px0 + pw) plx = px0 + pw - plw;
        gdi_round_rect(hdc, plx, py0 + 3, plw, 20, 16, pal->card_bg, pal->mint, 1);
        gdi_draw_rect_w(hdc, plx, py0 + 3, plw, 20, ph_lbl, g_fnt_small, pal->mint, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
    }

    /* Full-width Interactive Hover Scrub Guide & Tooltip */
    if (hv_in) {
        double hv_t = vga_clamp((double)(g_mouse_x - px0) / (double)pw, 0.0, 1.0) * t_max;
        int hx = g_mouse_x;
        gdi_dashed_line(hdc, hx, py0, hx, py0 + ph, pal->primary_bg);
        int near_i = -1;
        double best_dt = 0.04;
        for (int i = 0; i < r->n_pitch_curve; ++i) {
            double dt = fabs(r->pitch_curve[i].t - hv_t);
            if (dt < best_dt) { best_dt = dt; near_i = i; }
        }
        char l1[80], l2[80];
        int tip_y = g_mouse_y;
        if (near_i >= 0 && r->pitch_curve[near_i].f0 >= f_lo && r->pitch_curve[near_i].f0 <= f_hi) {
            double f0 = r->pitch_curve[near_i].f0;
            tip_y = py0 + (int)(ph * (1.0 - (f0 - f_lo) / (f_hi - f_lo)));
            gdi_circle(hdc, hx, tip_y, 5, pal->needle, pal->primary_bg, 2);
            char note[16];
            vga_hz_to_note(f0, note, sizeof(note));
            snprintf(l1, sizeof(l1), "t = %.2fs  |  %.1f Hz (%s)", hv_t, f0, note);
        } else {
            snprintf(l1, sizeof(l1), "t = %.2fs", hv_t);
        }
        snprintf(l2, sizeof(l2), vga_desk_str(li, DS_PLAY_FROM_FMT), hv_t);
        draw_tooltip_card(hdc, hx, tip_y, x + w, y + h, l1, l2, pal);
    }
}

static void draw_pitch_histogram(VgaCtx hdc, int x, int y, int w, int h, const VgaResult *r, const ThemePal *pal, int li) {
    int dark_ph = (strcmp(g_theme, "dark") == 0);
    gdi_elevated_card(hdc, x, y, w, h, 12, pal->chart_bg, pal->card_border, 1);
    gdi_radial_glow_in_rrect(x, y, w, h, 12, 1, x + 90, y + 40, 170, pal->male_glow, dark_ph ? 0.08 : 0.11);
    gdi_radial_glow_in_rrect(x, y, w, h, 12, 1, x + w - 90, y + 40, 170, pal->female_glow, dark_ph ? 0.08 : 0.11);
    int ml = 60, mr = 24, mt = 30, mb = 34;
    int pw = w - ml - mr, ph = h - mt - mb;
    int px0 = x + ml, py0 = y + mt;

    const double f_min = 60.0, f_max = 320.0;
    const int n_bins = 32;
    const double bw_hz = (f_max - f_min) / (double)n_bins;
    int counts[32];
    memset(counts, 0, sizeof(counts));
    int max_c = 1, tot_c = 0;
    for (int i = 0; i < r->n_modal_f0; ++i) {
        int b = (int)((r->modal_f0_values[i] - f_min) / bw_hz);
        if (b >= 0 && b < n_bins) { counts[b]++; tot_c++; if (counts[b] > max_c) max_c = counts[b]; }
    }
    if (tot_c == 0) tot_c = 1;

    /* Vertical grid lines behind bars */
    for (int fg = 80; fg <= 320; fg += 40) {
        int xg = px0 + (int)(pw * (((double)fg - f_min) / (f_max - f_min)));
        gdi_line(hdc, xg, py0, xg, py0 + ph, pal->grid, 1);
        char bl[16]; snprintf(bl, sizeof(bl), "%d", fg);
        gdi_text_w(hdc, xg - 10, py0 + ph + 6, bl, g_fnt_small, pal->muted);
    }

    int hv_bin = -1;
    int hv_in = !any_modal_open() && (g_mouse_x >= px0 && g_mouse_x <= px0 + pw && g_mouse_y >= py0 && g_mouse_y <= py0 + ph);
    if (hv_in) {
        double f_hv = f_min + ((double)(g_mouse_x - px0) / (double)pw) * (f_max - f_min);
        hv_bin = (int)((f_hv - f_min) / bw_hz);
        if (hv_bin < 0) hv_bin = 0;
        if (hv_bin >= n_bins) hv_bin = n_bins - 1;
    }

    /* Histogram bars over grid (clipped cleanly to baseline py0 + ph) */
    int sv_cx0 = g_clip_x0, sv_cy0 = g_clip_y0, sv_cx1 = g_clip_x1, sv_cy1 = g_clip_y1;
    int bar_y1 = vga_sx((double)(py0 + ph));
    if (bar_y1 < g_clip_y1) g_clip_y1 = bar_y1;
    for (int i = 0; i < n_bins; ++i) {
        if (counts[i] == 0 && i != hv_bin) continue;
        double fc = f_min + (i + 0.5) * bw_hz;
        uint32_t col = (fc >= 170.0) ? pal->female : ((fc <= 150.0) ? pal->male : pal->overlap);
        uint32_t fill = blend_rgb(pal->chart_bg, col, (i == hv_bin) ? 0.85 : 0.52);
        int bx1 = px0 + (int)(pw * ((i * bw_hz) / (f_max - f_min))) + 1;
        int bx2 = px0 + (int)(pw * (((i + 1) * bw_hz) / (f_max - f_min))) - 1;
        int bw_col = (bx2 - bx1 > 2) ? (bx2 - bx1) : 2;
        int bh = (int)((double)counts[i] / (double)max_c * (ph * 0.85));
        if (bh > 2) {
            gdi_round_rect(hdc, bx1, py0 + ph - bh, bw_col, bh + 4, 6, fill, fill, 0);
        } else if (bh > 0) {
            gdi_fill_rect(hdc, bx1, py0 + ph - bh, bw_col, bh, fill);
        }
    }
    g_clip_x0 = sv_cx0; g_clip_y0 = sv_cy0; g_clip_x1 = sv_cx1; g_clip_y1 = sv_cy1;
    gdi_line(hdc, px0, py0 + ph, px0 + pw, py0 + ph, pal->grid, 1);

    /* Overlaid Normal Curves (Typical Male ~120 Hz & Typical Female ~212 Hz) */
    const struct { double mu, sd; uint32_t col; int k; } curves[2] = {
        {120.0, 18.0, pal->male,   U_TYP_MALE},
        {212.0, 22.0, pal->female, U_TYP_FEMALE}
    };
    for (int c = 0; c < 2; ++c) {
        double lx = 0.0, ly = 0.0;
        for (int px_i = 0; px_i <= pw; px_i += 2) {
            double f = f_min + ((double)px_i / (double)pw) * (f_max - f_min);
            double z = (f - curves[c].mu) / curves[c].sd;
            double g = exp(-0.5 * z * z);
            double gx = (double)(px0 + px_i);
            double gy = (double)(py0 + ph) - g * (double)ph * 0.86;
            if (px_i > 0) gdi_line_aa(lx, ly, gx, gy, curves[c].col, 1.9, 0.96);
            lx = gx; ly = gy;
        }
        int cx = px0 + (int)(pw * ((curves[c].mu - f_min) / (f_max - f_min)));
        gdi_draw_rect_w(hdc, cx - 64, py0 + 2, 128, 16, vga_ui(li, curves[c].k), g_fnt_small, curves[c].col, DT_CENTER | DT_SINGLELINE);
    }

    if (r->f0_median >= f_min && r->f0_median <= f_max) {
        int xm = px0 + (int)(pw * ((r->f0_median - f_min) / (f_max - f_min)));
        gdi_line(hdc, xm, py0 + 18, xm, py0 + ph, pal->needle, 2);
    }

    char p10_s[64];
    snprintf(p10_s, sizeof(p10_s), "P10–P90: %.0f–%.0f Hz", r->f0_p10, r->f0_p90);
    gdi_draw_rect_w(hdc, px0 + pw - 200, py0 + 4, 194, 16, p10_s, g_fnt_small, pal->text, DT_RIGHT | DT_SINGLELINE);
    gdi_text_w(hdc, px0, y + 8, vga_ui(li, U_CHART_HIST), g_fnt_title, pal->text);

    if (hv_bin >= 0) {
        double b_lo = f_min + hv_bin * bw_hz;
        char note[16], l1[64], l2[64];
        vga_hz_to_note(b_lo + 0.5 * bw_hz, note, sizeof(note));
        snprintf(l1, sizeof(l1), "%.0f–%.0f Hz (%s)", b_lo, b_lo + bw_hz, note);
        snprintf(l2, sizeof(l2), "Frames: %d (%.1f%%)", counts[hv_bin], 100.0 * counts[hv_bin] / tot_c);
        draw_tooltip_card(hdc, g_mouse_x, g_mouse_y, x + w, y + h, l1, l2, pal);
    }
}

static void draw_vowel_space(VgaCtx hdc, int x, int y, int w, int h, const VgaResult *r, const ThemePal *pal, int li) {
    int dark_vs = (strcmp(g_theme, "dark") == 0);
    gdi_elevated_card(hdc, x, y, w, h, 12, pal->chart_bg, pal->card_border, 1);
    gdi_radial_glow_in_rrect(x, y, w, h, 12, 1, x + 80, y + 40, 175, pal->female_glow, dark_vs ? 0.08 : 0.11);
    gdi_radial_glow_in_rrect(x, y, w, h, 12, 1, x + w - 80, y + h - 36, 175, pal->male_glow, dark_vs ? 0.08 : 0.11);
    int ml = 54, mr = 22, mt = 36, mb = 42;
    int pw = w - ml - mr, ph = h - mt - mb;
    int px0 = x + ml, py0 = y + mt;

    const double f1_min = 200.0, f1_max = 950.0, f2_min = 750.0, f2_max = 2600.0;
    #define V_X(f2) (px0 + (int)((1.0 - (vga_clamp((f2), f2_min, f2_max) - f2_min) / (f2_max - f2_min)) * pw))
    #define V_Y(f1) (py0 + (int)(((vga_clamp((f1), f1_min, f1_max) - f1_min) / (f1_max - f1_min)) * ph))

    for (int f1g = 300; f1g <= 900; f1g += 200) {
        int yg = V_Y(f1g);
        gdi_line(hdc, px0, yg, px0 + pw, yg, pal->grid, 1);
        char b[16]; snprintf(b, sizeof(b), "%d", f1g);
        gdi_text_w(hdc, x + 16, yg - 6, b, g_fnt_small, pal->muted);
    }
    const int f2gs[5] = {1000, 1400, 1800, 2200, 2500};
    for (int i = 0; i < 5; ++i) {
        int xg = V_X(f2gs[i]);
        gdi_line(hdc, xg, py0, xg, py0 + ph, pal->grid, 1);
        char b[16]; snprintf(b, sizeof(b), "%d", f2gs[i]);
        gdi_text_w(hdc, xg - 14, py0 + ph + 6, b, g_fnt_small, pal->muted);
    }

    /* Smooth anti-aliased Male & Female vowel triangles matching Linux Cairo */
    const double mx_tri[3] = {(double)V_X(2250), (double)V_X(1200), (double)V_X(920)};
    const double my_tri[3] = {(double)V_Y(280),  (double)V_Y(680),  (double)V_Y(310)};
    const double fx_tri[3] = {(double)V_X(2600), (double)V_X(1400), (double)V_X(1020)};
    const double fy_tri[3] = {(double)V_Y(320),  (double)V_Y(800),  (double)V_Y(350)};
    for (int pass = 0; pass < 2; ++pass) {
        const double *txp = (pass == 0) ? mx_tri : fx_tri;
        const double *typ = (pass == 0) ? my_tri : fy_tri;
        uint32_t col = (pass == 0) ? pal->male : pal->female;
        gdi_fill_polygon_aa(txp, typ, 3, col, 0.14);
        for (int e = 0; e < 3; ++e) {
            int ne = (e + 1) % 3;
            gdi_line_aa(txp[e], typ[e], txp[ne], typ[ne], col, 1.8, 0.92);
        }
    }
    gdi_text_w(hdc, px0 + 10, py0 + ph - 38, vga_ui(li, U_TYP_MALE), g_fnt_small, pal->male);
    gdi_text_w(hdc, px0 + 10, py0 + ph - 22, vga_ui(li, U_TYP_FEMALE), g_fnt_small, pal->female);
    gdi_text_w(hdc, V_X(2460), py0 + 8, "/i/", g_fnt_small, pal->muted);
    gdi_text_w(hdc, V_X(1420), V_Y(790), "/a/", g_fnt_small, pal->muted);
    gdi_text_w(hdc, V_X(980),  V_Y(330), "/u/", g_fnt_small, pal->muted);

    int hv_in = !any_modal_open() && (g_mouse_x >= px0 && g_mouse_x <= px0 + pw && g_mouse_y >= py0 && g_mouse_y <= py0 + ph);
    int best_i = -1, best_d = 999999;
    for (int i = 0; i < r->n_vowel_points; ++i) {
        int vx = V_X(r->vowel_points[i].f2), vy = V_Y(r->vowel_points[i].f1);
        gdi_circle_f((double)vx + 0.5, (double)vy + 0.5, 2.8, pal->mint, pal->mint, 0.0, 0.78);
        if (hv_in) {
            int d = (vx - g_mouse_x) * (vx - g_mouse_x) + (vy - g_mouse_y) * (vy - g_mouse_y);
            if (d < best_d) { best_d = d; best_i = i; }
        }
    }
    if (r->n_vowel_points == 0) {
        const char *es = vga_ui(li, U_NOT_MEASURED);
        int ew = gdi_measure_text_w(hdc, es, g_fnt_small) + 26;
        if (ew < 120) ew = 120;
        if (ew > pw - 20) ew = pw - 20;
        gdi_round_rect(hdc, px0 + (pw - ew) / 2, py0 + ph / 2 - 12, ew, 24, 18, pal->sec_bg, pal->card_border, 1);
        gdi_draw_rect_w(hdc, px0 + (pw - ew) / 2, py0 + ph / 2 - 12, ew, 24, es, g_fnt_small, pal->muted, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    }

    if (r->f1_open_median > 0.0 && r->f2_median > 0.0) {
        int mx = V_X(r->f2_median), my = V_Y(r->f1_open_median);
        gdi_circle(hdc, mx, my, 6, pal->needle, pal->mint, 2);
        char olbl[32]; snprintf(olbl, sizeof(olbl), "Open F1=%.0f", r->f1_open_median);
        gdi_draw_rect_w(hdc, mx - 50, my - 20, 100, 16, olbl, g_fnt_small, pal->text, DT_CENTER | DT_SINGLELINE);
    }

    gdi_text_w(hdc, px0, y + 8, vga_ui(li, U_CHART_VOWEL), g_fnt_title, pal->text);
    gdi_draw_rect_w(hdc, px0, y + h - 20, pw, 16, vga_ui(li, U_F2_AXIS), g_fnt_small, pal->muted, DT_CENTER | DT_SINGLELINE);

    if (hv_in && best_i >= 0 && best_d < 1600) {
        int vx = V_X(r->vowel_points[best_i].f2), vy = V_Y(r->vowel_points[best_i].f1);
        gdi_circle(hdc, vx, vy, 6, pal->mint, pal->needle, 2);
        char l1[48], l2[64];
        snprintf(l1, sizeof(l1), "F1 (Openness): %.0f Hz", r->vowel_points[best_i].f1);
        snprintf(l2, sizeof(l2), "F2 (Brightness): %.0f Hz", r->vowel_points[best_i].f2);
        draw_tooltip_card(hdc, vx, vy, x + w, y + h, l1, l2, pal);
    }
    #undef V_X
    #undef V_Y
}

static void draw_vtl_ladder(VgaCtx hdc, int x, int y, int w, int h, const VgaResult *r, const ThemePal *pal, int li) {
    int dark_vl = (strcmp(g_theme, "dark") == 0);
    gdi_elevated_card(hdc, x, y, w, h, 12, pal->chart_bg, pal->card_border, 1);
    gdi_radial_glow_in_rrect(x, y, w, h, 12, 1, x + w - 80, y + 40, 175, pal->female_glow, dark_vl ? 0.08 : 0.11);
    gdi_radial_glow_in_rrect(x, y, w, h, 12, 1, x + 80, y + h - 36, 175, pal->male_glow, dark_vl ? 0.08 : 0.11);
    int ml = 56, mr = 24, mt = 40;
    int pw = w - ml - mr;
    int px0 = x + ml;
    gdi_text_w(hdc, px0, y + 8, vga_ui(li, U_CHART_RES), g_fnt_title, pal->text);

    const struct { const char *id; double mn, fn, spk, top; } rows[4] = {
        {"F1", 500.0,  620.0,  r->f1_median, 1000.0},
        {"F2", 1420.0, 1720.0, r->f2_median, 2600.0},
        {"F3", 2480.0, 2900.0, r->f3_median, 3500.0},
        {"F4", 3480.0, 4050.0, r->f4_median, 4700.0}
    };
    int ladder_h = (int)((h - 140) * 0.95);
    if (ladder_h < 160) ladder_h = 160;
    int step = ladder_h / 4;
    int hv_row = -1;

    for (int i = 0; i < 4; ++i) {
        int ry = y + mt + i * step + step / 2;
        if (!any_modal_open() && g_mouse_x >= px0 - 20 && g_mouse_x <= px0 + pw && abs(g_mouse_y - ry) <= step / 2 - 2) {
            hv_row = i;
            gdi_round_rect(hdc, px0 - 6, ry - 18, pw + 12, 36, 6, blend_rgb(pal->chart_bg, pal->grid, 0.45), pal->grid, 0);
        }
        gdi_text_w(hdc, px0 - 34, ry - 7, rows[i].id, g_fnt_bold, pal->text);
        gdi_line(hdc, px0, ry, px0 + pw, ry, pal->grid, 3);

        int xm = px0 + (int)((rows[i].mn / rows[i].top) * pw);
        int xf = px0 + (int)((rows[i].fn / rows[i].top) * pw);
        gdi_circle(hdc, xm, ry, 5, pal->male, pal->male, 0);
        char mb[24], fb[24];
        snprintf(mb, sizeof(mb), "M:%.0f", rows[i].mn);
        snprintf(fb, sizeof(fb), "F:%.0f", rows[i].fn);
        gdi_draw_rect_w(hdc, xm - 64, ry - 20, 56, 14, mb, g_fnt_small, pal->male, DT_RIGHT | DT_SINGLELINE);
        gdi_circle(hdc, xf, ry, 5, pal->female, pal->female, 0);
        gdi_draw_rect_w(hdc, xf + 8, ry - 20, 56, 14, fb, g_fnt_small, pal->female, DT_LEFT | DT_SINGLELINE);

        if (rows[i].spk > 0.0) {
            int xs = px0 + (int)(vga_clamp(rows[i].spk / rows[i].top, 0.02, 0.98) * pw);
            gdi_circle(hdc, xs, ry, 9, blend_rgb(pal->chart_bg, pal->mint, 0.35), pal->mint, 0);
            gdi_circle(hdc, xs, ry, 5, pal->needle, pal->needle, 0);
            char yb[32]; snprintf(yb, sizeof(yb), "%s: %.0f Hz", vga_ui(li, U_YOU_WORD), rows[i].spk);
            int yx = xs - 48;
            if (yx < px0 - 12) yx = px0 - 12;
            if (yx + 96 > px0 + pw + 12) yx = px0 + pw + 12 - 96;
            gdi_draw_rect_w(hdc, yx, ry + 8, 96, 15, yb, g_fnt_small, pal->mint, DT_CENTER | DT_SINGLELINE);
        }
    }

    int vy = y + mt + ladder_h + 24;
    gdi_text_w(hdc, px0, vy - 20, vga_ui(li, U_VTL_SUB), g_fnt_title, pal->text);
    const double v_lo = 13.0, v_hi = 19.0;
    #define VX_CM(cm) (px0 + (int)(vga_clamp(((cm) - v_lo) / (v_hi - v_lo), 0.0, 1.0) * pw))
    gdi_fill_rect(hdc, VX_CM(13.5), vy, VX_CM(15.4) - VX_CM(13.5), 14, blend_rgb(pal->chart_bg, pal->female, 0.35));
    gdi_fill_rect(hdc, VX_CM(15.4), vy, VX_CM(16.3) - VX_CM(15.4), 14, blend_rgb(pal->chart_bg, pal->overlap, 0.35));
    gdi_fill_rect(hdc, VX_CM(16.3), vy, VX_CM(18.5) - VX_CM(16.3), 14, blend_rgb(pal->chart_bg, pal->male, 0.35));
    for (int i = 0; i < 6; ++i) {
        double cm = 13.5 + i * 1.0;
        char b[20]; snprintf(b, sizeof(b), "%.1f cm", cm);
        gdi_draw_rect_w(hdc, VX_CM(cm) - 24, vy + 18, 48, 14, b, g_fnt_small, pal->muted, DT_CENTER | DT_SINGLELINE);
    }
    if (r->vtl_cm > 0.0) {
        int xv = VX_CM(r->vtl_cm);
        gdi_round_rect(hdc, xv - 3, vy - 3, 6, 20, 2, pal->needle, pal->mint, 1);
        char vb[24]; snprintf(vb, sizeof(vb), "%.2f cm", r->vtl_cm);
        gdi_draw_rect_w(hdc, xv - 40, vy + 34, 80, 16, vb, g_fnt_small, pal->mint, DT_CENTER | DT_SINGLELINE);
    }
    #undef VX_CM

    if (hv_row >= 0) {
        char l1[48], l2[64];
        if (rows[hv_row].spk > 0.0) snprintf(l1, sizeof(l1), "%s: %.0f Hz", rows[hv_row].id, rows[hv_row].spk);
        else snprintf(l1, sizeof(l1), "%s: N/A", rows[hv_row].id);
        snprintf(l2, sizeof(l2), "Female Norm: ~%.0f Hz | Male Norm: ~%.0f Hz", rows[hv_row].fn, rows[hv_row].mn);
        draw_tooltip_card(hdc, g_mouse_x, g_mouse_y, x + w, y + h, l1, l2, pal);
    }
}

/* -------------------------------------------------------------------------
   Paint Routines: HeaderBar, Welcome, Live Studio, Verdict + 5 Tabs, Settings
   ------------------------------------------------------------------------- */
static void paint_header(VgaCtx hdc, int W, const ThemePal *pal, int li) {
    int dark_hdr = (strcmp(g_theme, "dark") == 0);
    gdi_fill_rect(hdc, 0, 0, W, g_header_h, pal->header_bg);
    gdi_radial_glow(W * 12 / 100, 0, 220, pal->female_glow, dark_hdr ? 0.065 : 0.085);
    gdi_radial_glow(W * 88 / 100, 0, 220, pal->male_glow,   dark_hdr ? 0.065 : 0.085);
    gdi_line(hdc, 0, g_header_h - 1, W, g_header_h - 1, pal->header_line, 1);

    /* Left Action Cluster: App Icon + Open Audio + Live Record + Play */
    int lx = 10;
    add_hit(lx, 11, 30, 30, ACT_OPEN_HELP, 0, 1);
    draw_app_icon_badge(hdc, lx, 11, 30, pal);
    lx += 36;
    const char *open_s = vga_ui(li, U_OPEN_AUDIO);
    const char *live_s = vga_ui(li, U_LIVE_RECORD);
    int open_w = gdi_measure_text_w(hdc, open_s, g_fnt_bold) + 26;
    if (open_w < 96) open_w = 96;
    if (open_w > 148) open_w = 148;
    int live_w = gdi_measure_text_w(hdc, live_s, g_fnt_bold) + 26;
    if (live_w < 96) live_w = 96;
    if (live_w > 148) live_w = 148;

    draw_btn(hdc, lx, 10, open_w, 32, 7, open_s, 0,
             pal->primary_bg, pal->primary_hov, pal->primary_bg, 0, rgb(255, 255, 255),
             g_fnt_bold, ACT_OPEN_FILE, 0, 1, 1);
    lx += open_w + 6;
    draw_btn(hdc, lx, 10, live_w, 32, 7, live_s, 0,
             g_live_active ? pal->coral : pal->sec_bg, g_live_active ? pal->coral : pal->sec_hov,
             pal->sec_bg, 0, g_live_active ? rgb(255, 255, 255) : pal->text,
             g_fnt_bold, ACT_GO_LIVE, 0, 1, 1);
    if (g_live_active) {
        gdi_circle_f((double)(lx + 11), 26.0, 3.6, rgb(255, 255, 255), rgb(255, 255, 255), 0.0, 0.95);
    }
    lx += live_w + 6;
    int can_play = (g_has_result && g_play_n > 0);
    draw_btn(hdc, lx, 10, 34, 32, 7, "", g_playing ? 7 : 6,
             g_playing ? pal->coral : (can_play ? pal->sec_bg : pal->header_bg),
             can_play ? (g_playing ? pal->coral : pal->sec_hov) : pal->header_bg,
             can_play ? pal->sec_bg : pal->card_border, can_play ? 0 : 1,
             can_play ? (g_playing ? rgb(255, 255, 255) : pal->text) : pal->muted,
             g_fnt_bold, ACT_PLAY_TOGGLE, 0, 1, can_play);
    int left_end = lx + 42;

    /* Right Action Cluster + Adwaita Circular Window Controls */
    int rx = W - 12;
    /* Close circle */
    int c_idx = add_hit(rx - 28, 12, 28, 28, ACT_WIN_CLOSE, 0, 1);
    int c_hov = (c_idx >= 0 && g_hover_idx == c_idx);
    double wcx = (double)(rx - 14), wcy = 26.0;
    gdi_circle_f(wcx, wcy, 13.0, c_hov ? pal->coral : pal->sec_bg, pal->sec_bg, 0.0, 1.0);
    gdi_line_aa(wcx - 4.0, wcy - 4.0, wcx + 4.0, wcy + 4.0, c_hov ? rgb(255, 255, 255) : pal->text, 1.7, 1.0);
    gdi_line_aa(wcx - 4.0, wcy + 4.0, wcx + 4.0, wcy - 4.0, c_hov ? rgb(255, 255, 255) : pal->text, 1.7, 1.0);
    rx -= 34;

    /* Maximize / Restore circle (up chevron) */
    int m_idx = add_hit(rx - 28, 12, 28, 28, ACT_WIN_MAX, 0, 1);
    int m_hov = (m_idx >= 0 && g_hover_idx == m_idx);
    wcx = (double)(rx - 14);
    gdi_circle_f(wcx, wcy, 13.0, m_hov ? pal->sec_hov : pal->sec_bg, pal->sec_bg, 0.0, 1.0);
    gdi_line_aa(wcx - 4.5, wcy + 2.0, wcx,       wcy - 2.5, pal->text, 1.7, 1.0);
    gdi_line_aa(wcx,       wcy - 2.5, wcx + 4.5, wcy + 2.0, pal->text, 1.7, 1.0);
    rx -= 34;

    /* Minimize circle (down chevron) */
    int n_idx = add_hit(rx - 28, 12, 28, 28, ACT_WIN_MIN, 0, 1);
    int n_hov = (n_idx >= 0 && g_hover_idx == n_idx);
    wcx = (double)(rx - 14);
    gdi_circle_f(wcx, wcy, 13.0, n_hov ? pal->sec_hov : pal->sec_bg, pal->sec_bg, 0.0, 1.0);
    gdi_line_aa(wcx - 4.5, wcy - 2.0, wcx,       wcy + 2.5, pal->text, 1.7, 1.0);
    gdi_line_aa(wcx,       wcy + 2.5, wcx + 4.5, wcy - 2.0, pal->text, 1.7, 1.0);
    rx -= 40;

    /* Settings Gear + Quick Theme Toggle (Sun/Moon) + Help (?) + Single Modern Export ▾ Menu */
    draw_btn(hdc, rx - 32, 10, 32, 32, 7, "", 8, pal->sec_bg, pal->sec_hov, pal->sec_bg, 0, pal->text, g_fnt_bold, ACT_OPEN_SETTINGS, 0, 1, 1);
    rx -= 38;
    draw_btn(hdc, rx - 32, 10, 32, 32, 7, "", dark_hdr ? 17 : 18, pal->sec_bg, pal->sec_hov, pal->sec_bg, 0,
             dark_hdr ? pal->overlap : pal->primary_bg, g_fnt_bold, ACT_SET_THEME, dark_hdr ? 1 : 0, 1, 1);
    rx -= 38;
    draw_btn(hdc, rx - 32, 10, 32, 32, 7, "", 11, pal->sec_bg, pal->sec_hov, pal->sec_bg, 0, pal->text, g_fnt_bold, ACT_OPEN_HELP, 0, 1, 1);
    rx -= 38;

    int can_export = (g_has_result || g_play_n > 0 || g_live_len >= 4410);
    char exp_lbl[48];
    snprintf(exp_lbl, sizeof(exp_lbl), "%s  ▾", vga_ui(li, U_EXPORT_BTN));
    int exp_w = gdi_measure_text_w(hdc, exp_lbl, g_fnt_bold) + 36;
    if (exp_w < 96) exp_w = 96;
    if (exp_w > 140) exp_w = 140;
    g_export_btn_x = rx - exp_w;
    g_export_btn_w = exp_w;

    draw_btn(hdc, g_export_btn_x, 10, exp_w, 32, 7, exp_lbl, 12,
             can_export ? (g_show_export_menu ? pal->tab_act : pal->sec_bg) : pal->header_bg,
             pal->sec_hov,
             g_show_export_menu ? pal->primary_bg : pal->card_border,
             (can_export && !g_show_export_menu) ? 0 : 1,
             can_export ? pal->text : pal->muted, g_fnt_bold, ACT_TOGGLE_EXPORT_MENU, 0, 1, can_export);
    int right_start = g_export_btn_x - 10;

    /* Two-row divider when narrow logical width triggers compact 92px header */
    int two_row = (g_header_h > 52);
    if (two_row) gdi_line(hdc, 0, 51, W, 51, pal->header_line, 1);

    /* Center / Row-2 5-Tab Switcher — clean fit + active bottom accent indicator */
    int avail = two_row ? (W - 24) : (right_start - left_end);
    int area_x = two_row ? 12 : left_end;
    int tab_y = two_row ? 56 : 10;
    int tab_h = two_row ? 30 : 32;
    int ul_y  = tab_y + tab_h - 2;
    if (avail >= 260) {
        static const int tab_keys[5] = {U_TAB_OVERVIEW, U_TAB_COACHING, U_TAB_PITCH, U_TAB_FORMANTS, U_TAB_DETAILS};
        int tw_full[5];
        int sum_w = 0;
        for (int i = 0; i < 5; ++i) {
            tw_full[i] = gdi_measure_text_w(hdc, vga_ui(li, tab_keys[i]), g_fnt_bold) + 34;
            sum_w += tw_full[i] + 4;
        }
        sum_w -= 4;
        double scale = (avail < sum_w) ? ((double)avail / (double)sum_w) : 1.0;
        int actual_w = (int)((double)sum_w * scale);
        int tx = area_x + (avail - actual_w) / 2;
        for (int i = 0; i < 5; ++i) {
            int bw = (int)((double)tw_full[i] * scale);
            int act = (g_mode == MODE_RESULT && g_tab == i);
            uint32_t bg = act ? pal->tab_act : pal->header_bg;
            uint32_t t_col = act ? pal->text : (g_has_result ? pal->text : blend_rgb(pal->muted, pal->header_bg, 0.25));
            draw_btn(hdc, tx, tab_y, bw, tab_h, 7, vga_ui(li, tab_keys[i]), i + 1,
                     bg, pal->sec_bg, act ? pal->card_border : bg, act ? 1 : 0,
                     t_col, g_fnt_bold, ACT_TAB_SELECT, i, 1, 1);
            if (act && bw > 24) {
                gdi_draw_f2m_gradient_bar(hdc, tx + 10, ul_y, bw - 20, 2, 2, pal);
            }
            tx += bw + (int)(4.0 * scale);
        }
    }
}

static void paint_welcome(VgaCtx hdc, int W, int H, const ThemePal *pal, int li) {
    gdi_ambient_aurora(W, H, pal);
    int card_w = (W - 48 < 720) ? (W - 48) : 720;
    if (card_w < 320) card_w = W - 24;
    int card_x = (W - card_w) / 2;
    int dw = card_w - 56;
    int compact = (H - g_header_h < 510);
    int show_trust = (H - g_header_h >= 560);
    int pad_v = compact ? 14 : 22;
    int wh = compact ? 68 : 108;
    int dh = gdi_measure_wrapped_h(hdc, vga_ui(li, U_WELCOME_DESC), dw, g_fnt_body);
    int title_off = pad_v + wh + (compact ? 12 : 20);
    int desc_off  = title_off + (compact ? 36 : 42);
    int btn_off   = desc_off + dh + (compact ? 14 : 22);
    int goal_off  = btn_off + (compact ? 48 : 54);
    int card_h    = goal_off + 28 + pad_v;
    int tot_h     = card_h + (show_trust ? 40 : 0);
    int y0 = g_header_h + ((H - 36) - g_header_h - tot_h) / 2;
    if (y0 < g_header_h + 10) y0 = g_header_h + 10;

    /* 1. Luminous Studio Hero Card with Dual Pink & Blue Radiance */
    gdi_radiance_card(hdc, card_x, y0, card_w, card_h, 22, pal->card_bg, pal->card_border, 1, pal, 1.20);
    gdi_draw_f2m_gradient_bar(hdc, card_x + 18, y0 + 1, card_w - 36, 3, 2, pal);

    /* 2. Inner Animated Studio Wave Stage */
    int ww = card_w - 40;
    int wx = card_x + 20;
    int wy = y0 + pad_v;
    int dark_w = (strcmp(g_theme, "dark") == 0);
    gdi_studio_card(hdc, wx, wy, ww, wh, 16, pal->chart_bg, pal->sum_border, 1);
    gdi_radial_glow_in_rrect(wx, wy, ww, wh, 16, 1, wx + ww / 4, wy + wh / 2, 160, pal->female_glow, dark_w ? 0.14 : 0.18);
    gdi_radial_glow_in_rrect(wx, wy, ww, wh, 16, 1, wx + (3 * ww) / 4, wy + wh / 2, 160, pal->male_glow, dark_w ? 0.14 : 0.18);

    int n_bars = 36;
    double step = (double)(ww - 40) / (double)n_bars;
    int mid_y = wy + wh / 2;
    for (int i = 0; i < n_bars; ++i) {
        int bx = wx + 20 + (int)(i * step + step * 0.3);
        double env = sin(M_PI * (i + 0.5) / (double)n_bars);
        double amp = (0.30 + 0.65 * fabs(sin(g_anim_phase * 1.15 + i * 0.34))) * (wh * 0.36) * env;
        uint32_t base_c = (i < n_bars * 0.4) ? pal->female : ((i < n_bars * 0.65) ? pal->mint : pal->male);
        uint32_t col = blend_rgb(pal->chart_bg, base_c, dark_w ? 0.34 : 0.38);
        int bw = (int)(step * 0.42); if (bw < 3) bw = 3;
        gdi_round_rect(hdc, bx, mid_y - (int)amp, bw, (int)(amp * 2.0), 3, col, col, 0);
    }
    const struct { double freq, spd, amp_r; int ci; } waves[3] = {
        {2.2,  1.0, 0.28, 0},
        {3.1, -1.4, 0.20, 1},
        {1.7,  0.7, 0.24, 2}
    };
    for (int l = 0; l < 3; ++l) {
        uint32_t wc = (waves[l].ci == 0) ? pal->female : ((waves[l].ci == 1) ? pal->mint : pal->male);
        double px0 = 0.0, py0 = (double)mid_y;
        for (int ox = 16; ox <= ww - 16; ox += 2) {
            double u = (double)(ox - 16) / (double)(ww - 32);
            double env = pow(sin(M_PI * u), 1.2);
            double yy = (double)mid_y + sin(u * M_PI * 2.0 * waves[l].freq + g_anim_phase * waves[l].spd) * ((double)wh * waves[l].amp_r * env);
            if (ox > 16) gdi_line_aa((double)wx + px0, py0, (double)(wx + ox), yy, wc, 2.2, 0.94);
            px0 = (double)ox; py0 = yy;
        }
    }

    /* 3. Title, Description, Primary/Secondary Pill CTAs & Voice Goal Pill */
    gdi_draw_rect_w(hdc, card_x + 24, y0 + title_off, card_w - 48, 36,
                    vga_ui(li, U_APP_TITLE),
                    g_fnt_big, pal->text, DT_CENTER | DT_SINGLELINE | DT_END_ELLIPSIS);

    gdi_draw_rect_w(hdc, (W - dw) / 2, y0 + desc_off, dw, dh + 10,
                    vga_ui(li, U_WELCOME_DESC), g_fnt_body, pal->muted, DT_CENTER | DT_WORDBREAK);

    const char *bf = vga_ui(li, U_CHOOSE_FILE);
    const char *bl = vga_ui(li, U_RECORD_LIVE);
    int w1 = gdi_measure_text_w(hdc, bf, g_fnt_title) + 42;
    if (w1 < 188) w1 = 188;
    if (w1 > 286) w1 = 286;
    int w2 = gdi_measure_text_w(hdc, bl, g_fnt_title) + 42;
    if (w2 < 196) w2 = 196;
    if (w2 > 296) w2 = 296;
    if (w1 + w2 + 14 > card_w - 36) {
        int avail_b = card_w - 50;
        w1 = avail_b / 2;
        w2 = avail_b - w1;
    }
    int bx1 = W / 2 - (w1 + w2 + 14) / 2;
    int bx2 = bx1 + w1 + 14;
    draw_btn(hdc, bx1, y0 + btn_off, w1, 42, 40, bf, 0,
             pal->primary_bg, pal->primary_hov, pal->primary_bg, 0, rgb(255, 255, 255), g_fnt_title, ACT_OPEN_FILE, 0, 0, 1);
    draw_btn(hdc, bx2, y0 + btn_off, w2, 42, 40, bl, 0,
             pal->sec_bg, pal->sec_hov, pal->card_border, 1, pal->text, g_fnt_title, ACT_GO_LIVE, 0, 0, 1);

    /* Clickable active Voice Goal pill */
    int gy = y0 + goal_off;
    const char *id_name = vga_ui(li, U_NA);
    uint32_t id_col = pal->muted;
    uint32_t id_bg  = pal->sec_bg;
    if (strcmp(g_identity, "female") == 0) { id_name = vga_desk_str(li, DS_ONB_FEMALE); id_col = pal->female; id_bg = pal->female_bg; }
    else if (strcmp(g_identity, "male") == 0) { id_name = vga_desk_str(li, DS_ONB_MALE); id_col = pal->male; id_bg = pal->male_bg; }
    else if (strcmp(g_identity, "nonbinary") == 0) {
        id_name = vga_desk_str(li, DS_ONB_NB);
        id_col = dark_w ? pal->purple_txt : rgb(124, 58, 237);
        id_bg  = pal->purple_bg;
    }
    char goal_s[96];
    snprintf(goal_s, sizeof(goal_s), "%s: %s  ▾", vga_desk_str(li, DS_GOAL_LBL), id_name);
    int gw = gdi_measure_text_w(hdc, goal_s, g_fnt_small) + 44;
    if (gw < 168) gw = 168;
    if (gw > card_w - 40) gw = card_w - 40;
    int gx = (W - gw) / 2;
    int g_idx = add_hit(gx, gy, gw, 28, ACT_OPEN_ONBOARDING, 0, 0);
    int g_hov = (g_idx >= 0 && g_hover_idx == g_idx);
    gdi_round_rect(hdc, gx, gy, gw, 28, 28, g_hov ? pal->sec_hov : id_bg, id_col, 1);
    gdi_circle_f((double)(gx + 15), (double)(gy + 14), 4.2, id_col, id_col, 0.0, 1.0);
    gdi_draw_rect_w(hdc, gx + 25, gy, gw - 35, 28, goal_s, g_fnt_small, pal->text, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);

    if (show_trust) {
        const char *tp[3] = {
            vga_desk_str(li, DS_TRUST_OFFLINE),
            vga_desk_str(li, DS_TRUST_FORMATS),
            vga_desk_str(li, DS_TRUST_PILLARS)
        };
        uint32_t tfg[3] = {pal->mint, pal->male, pal->female};
        uint32_t tbg[3] = {pal->green_bg, pal->male_bg, pal->female_bg};
        int tpw[3], tot_tp = 0;
        for (int i = 0; i < 3; ++i) {
            tpw[i] = gdi_measure_text_w(hdc, tp[i], g_fnt_small) + 24;
            if (tpw[i] < 100) tpw[i] = 100;
            tot_tp += tpw[i] + ((i < 2) ? 10 : 0);
        }
        int tx = (W - tot_tp) / 2, ty = y0 + card_h + 14;
        for (int i = 0; i < 3; ++i) {
            gdi_round_rect(hdc, tx, ty, tpw[i], 25, 25, dark_w ? pal->card_bg : tbg[i], dark_w ? pal->card_border : tfg[i], 1);
            gdi_draw_rect_w(hdc, tx, ty, tpw[i], 25, tp[i], g_fnt_small, tfg[i], DT_CENTER | DT_VCENTER | DT_SINGLELINE);
            tx += tpw[i] + 10;
        }
    }

    gdi_draw_rect_w(hdc, 24, H - 32, W - 48, 20, vga_ui(li, U_HINT_SHORTCUTS), g_fnt_small, pal->muted, DT_CENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    g_scroll_max = 0.0;
}

static void paint_live_mode(VgaCtx hdc, int W, int H, const ThemePal *pal, int li) {
    gdi_ambient_aurora(W, H, pal);
    int mw = (W - 44 > 1160) ? 1160 : (W - 44);
    int mx = (W - mw) / 2;
    int y0 = g_header_h + 14;
    int y = y0 - (int)g_scroll_y;
    int dark = (strcmp(g_theme, "dark") == 0);

    int sv_live = vga_clip_push(hdc, 1, g_header_h, W - 1, H - 1);
    g_hit_clip_on = 1; g_hit_clip_y0 = g_header_h; g_hit_clip_y1 = H - 1;

    /* 0. Optional Active Practice Drill Banner */
    if (g_has_active_drill) {
        const char *ex_t = g_active_drill.exercise_title;
        const char *drill_name = (ex_t[0] && strcmp(ex_t, vga_ui(li, U_DRILL_LBL)) != 0)
            ? ex_t : g_active_drill.title;
        char banner_title[256];
        snprintf(banner_title, sizeof(banner_title), "%s: %s", vga_desk_str(li, DS_ACTIVE_DRILL), drill_name);
        int sh = gdi_measure_wrapped_h(hdc, g_active_drill.exercise_steps, mw - 40, g_fnt_body);
        int has_tgt = (g_active_drill.current_vs_target[0] != '\0');
        int dcard_h = 52 + (has_tgt ? 20 : 0) + sh;
        gdi_elevated_card(hdc, mx, y, mw, dcard_h, 14, pal->sum_bg, pal->sum_border, 1);
        gdi_draw_rect_w(hdc, mx + 18, y + 12, mw - 64, 22, banner_title, g_fnt_title, pal->text, DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS);
        draw_btn(hdc, mx + mw - 40, y + 8, 28, 28, 8, "", 16,
                 pal->sec_bg, pal->sec_hov, pal->card_border, 1, pal->text, g_fnt_bold, ACT_DISMISS_DRILL, 0, 0, 1);
        int ty = y + 38;
        if (has_tgt) {
            gdi_draw_rect_w(hdc, mx + 18, ty, mw - 36, 18, g_active_drill.current_vs_target, g_fnt_small, pal->mint, DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS);
            ty += 20;
        }
        gdi_draw_rect_w(hdc, mx + 18, ty, mw - 36, sh + 6, g_active_drill.exercise_steps, g_fnt_body, pal->text, DT_LEFT | DT_WORDBREAK);
        y += dcard_h + 10;
    }

    /* 1. Prompt Card matching Linux GTK4 (larger prompt text + dynamic Speaking Mode dropdown) */
    const char *pbody = vga_get_passage_body(g_lang, g_prompt_idx);
    int bh = gdi_measure_wrapped_h(hdc, pbody, mw - 40, g_fnt_prompt);
    int pcard_h = bh + 76;
    gdi_elevated_card(hdc, mx, y, mw, pcard_h, 14, pal->card_bg, pal->card_border, 1);
    const char *live_t = vga_ui(li, U_LIVE_TITLE);
    int lt_w = gdi_measure_text_w(hdc, live_t, g_fnt_h2);
    gdi_draw_rect_w(hdc, mx + 20, y + 14, mw - 240, 26, live_t, g_fnt_h2, pal->text, DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS);

    char dd_lbl[96];
    snprintf(dd_lbl, sizeof(dd_lbl), "%s  ▾", vga_get_passage_title(g_lang, g_prompt_idx));
    int dd_w = gdi_measure_text_w(hdc, dd_lbl, g_fnt_bold) + 32;
    if (dd_w < 230) dd_w = 230;
    int max_dd = mw - lt_w - 44;
    if (max_dd < 170) max_dd = 170;
    if (dd_w > 340) dd_w = 340;
    if (dd_w > max_dd) dd_w = max_dd;
    int dd_x = mx + mw - dd_w - 16;
    if (dd_x - (mx + 20 + lt_w) > 190) {
        gdi_draw_rect_w(hdc, dd_x - 210, y + 10, 200, 32,
                        vga_ui(li, U_PROMPT_MODE),
                        g_fnt_small, pal->muted, DT_RIGHT | DT_VCENTER | DT_SINGLELINE);
    }
    g_prompt_btn_y = y + 46;
    draw_btn(hdc, dd_x, y + 10, dd_w, 32, 14, dd_lbl, 0,
             pal->sec_bg, pal->sec_hov, g_show_prompt_menu ? pal->primary_bg : pal->card_border, 1,
             pal->text, g_fnt_bold, ACT_TOGGLE_PROMPT_MENU, 0, 0, 1);

    gdi_draw_rect_w(hdc, mx + 20, y + 52, mw - 40, bh + 10, pbody, g_fnt_prompt, pal->text, DT_LEFT | DT_WORDBREAK);
    y += pcard_h + 12;

    /* 2. Verdict/Control Card with Dual Pink & Blue Studio Radiance */
    gdi_radiance_card(hdc, mx, y, mw, 168, 14, pal->card_bg, pal->card_border, 1, pal, 1.05);
    gdi_draw_f2m_gradient_bar(hdc, mx + 14, y + 1, mw - 28, 3, 2, pal);
    char lf[24], lm[24];
    if (g_live_snap.voiced_count > 0) {
        snprintf(lf, sizeof(lf), "%.1f%%", g_live_snap.overall_female_pct);
        snprintf(lm, sizeof(lm), "%.1f%%", g_live_snap.overall_male_pct);
    } else {
        snprintf(lf, sizeof(lf), "--%%");
        snprintf(lm, sizeof(lm), "--%%");
    }
    int side_w = (mw < 760) ? 124 : 196;
    gdi_text_w(hdc, mx + 24, y + 14, lf, g_fnt_hero, pal->female);
    gdi_draw_rect_w(hdc, mx + 24, y + 56, side_w, 18, vga_ui(li, U_FEMALE_LIKELIHOOD), g_fnt_small, pal->muted, DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS);
    gdi_draw_rect_w(hdc, mx + mw - 24 - side_w, y + 14, side_w, 40, lm, g_fnt_hero, pal->male, DT_RIGHT | DT_SINGLELINE);
    gdi_draw_rect_w(hdc, mx + mw - 24 - side_w, y + 56, side_w, 18, vga_ui(li, U_MALE_LIKELIHOOD), g_fnt_small, pal->muted, DT_RIGHT | DT_SINGLELINE | DT_END_ELLIPSIS);

    int cx = mx + 24 + side_w + 12;
    int cw = mw - 2 * (side_w + 36);
    if (cw < 160) {
        cw = (mw >= 400) ? (mw - 260) : (mw - 48);
        cx = mx + (mw - cw) / 2;
    }
    int el_m = (int)(g_live_snap.elapsed_s / 60.0);
    double el_sec = g_live_snap.elapsed_s - (double)el_m * 60.0;
    char lmeta[160];
    snprintf(lmeta, sizeof(lmeta),
             "%s: %02d:%04.1f   %s: %.1fs   %s: %.28s",
             vga_ui(li, U_ELAPSED_WORD), el_m, el_sec,
             vga_ui(li, U_VOICED_WORD), g_live_snap.voiced_s,
             vga_ui(li, U_INPUT_WORD), g_in_dev_names[g_mic_dev_idx]);
    gdi_draw_rect_w(hdc, cx, y + 16, cw, 20, lmeta, g_fnt_small, pal->muted, DT_CENTER | DT_SINGLELINE | DT_END_ELLIPSIS);

    gdi_round_rect(hdc, cx, y + 40, cw, 10, 10, pal->chart_bg, pal->card_border, 1);
    double rms_w = vga_clamp(g_live_snap.level_rms * 7.5, 0.0, 1.0);
    if (rms_w > 0.02) {
        uint32_t lvl_c = (rms_w > 0.88) ? pal->coral : ((rms_w < 0.15) ? pal->muted : pal->mint);
        gdi_round_rect(hdc, cx, y + 40, (int)(cw * rms_w), 10, 10, lvl_c, lvl_c, 0);
    }

    char st[128];
    if (g_live_active && g_auto_stop_s > 0) {
        int rem = g_auto_stop_s - (int)g_live_snap.elapsed_s; if (rem < 0) rem = 0;
        snprintf(st, sizeof(st), vga_ui(li, U_AUTOSTOP_FMT), rem);
    } else if (g_live_active) {
        snprintf(st, sizeof(st), "%s", vga_ui(li, U_LISTENING));
    } else {
        snprintf(st, sizeof(st), "%s", vga_ui(li, U_LIVE_WAIT));
    }
    gdi_draw_rect_w(hdc, cx, y + 54, cw, 18, st, g_fnt_small, pal->muted, DT_CENTER | DT_SINGLELINE | DT_END_ELLIPSIS);

    /* Live Pitch + Live Resonance quick-feedback pills */
    char lp_s[64], lv_s[64], lp_nt[16];
    double f0_show = (g_live_snap.cur_f0 > 0.0) ? g_live_snap.cur_f0 : g_live_snap.f0_median;
    if (f0_show > 0.0) {
        vga_hz_to_note(f0_show, lp_nt, sizeof(lp_nt));
        snprintf(lp_s, sizeof(lp_s), "%s: %.0f Hz (%s)", vga_desk_str(li, DS_LIVE_PITCH), f0_show, lp_nt);
    } else {
        snprintf(lp_s, sizeof(lp_s), "%s: --", vga_desk_str(li, DS_LIVE_PITCH));
    }
    if (g_live_snap.vtl_cm > 0.0) {
        snprintf(lv_s, sizeof(lv_s), "%s: %.1f cm", vga_desk_str(li, DS_LIVE_RES), g_live_snap.vtl_cm);
    } else {
        snprintf(lv_s, sizeof(lv_s), "%s: --", vga_desk_str(li, DS_LIVE_RES));
    }
    int pw1 = gdi_measure_text_w(hdc, lp_s, g_fnt_small) + 22; if (pw1 < 120) pw1 = 120;
    int pw2 = gdi_measure_text_w(hdc, lv_s, g_fnt_small) + 22; if (pw2 < 128) pw2 = 128;
    int px_pills = mx + (mw - (pw1 + 10 + pw2)) / 2;
    gdi_round_rect(hdc, px_pills, y + 78, pw1, 24, 24, pal->win_bg, pal->card_border, 1);
    gdi_draw_rect_w(hdc, px_pills, y + 78, pw1, 24, lp_s, g_fnt_small, (f0_show > 0.0) ? pal->mint : pal->muted, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
    gdi_round_rect(hdc, px_pills + pw1 + 10, y + 78, pw2, 24, 24, pal->win_bg, pal->card_border, 1);
    gdi_draw_rect_w(hdc, px_pills + pw1 + 10, y + 78, pw2, 24, lv_s, g_fnt_small, (g_live_snap.vtl_cm > 0.0) ? pal->mint : pal->muted, DT_CENTER | DT_VCENTER | DT_SINGLELINE);

    int by = y + 114;
    const char *bs1 = vga_ui(li, U_START_REC);
    const char *bs2 = vga_ui(li, U_STOP_REEVAL);
    const char *bs3 = g_live_active ? vga_desk_str(li, DS_CANCEL) : vga_ui(li, U_BACK);
    int bw1 = gdi_measure_text_w(hdc, bs1, g_fnt_bold) + 34; if (bw1 < 156) bw1 = 156; if (bw1 > 210) bw1 = 210;
    int bw2 = gdi_measure_text_w(hdc, bs2, g_fnt_bold) + 34; if (bw2 < 220) bw2 = 220; if (bw2 > 300) bw2 = 300;
    int bw3 = gdi_measure_text_w(hdc, bs3, g_fnt_bold) + 34; if (bw3 < 96) bw3 = 96; if (bw3 > 144) bw3 = 144;
    if (bw1 + bw2 + bw3 + 20 > mw - 24) {
        double bs = (double)(mw - 44) / (double)(bw1 + bw2 + bw3);
        bw1 = (int)(bw1 * bs); bw2 = (int)(bw2 * bs); bw3 = (int)(bw3 * bs);
    }
    int bx0 = mx + (mw - (bw1 + bw2 + bw3 + 20)) / 2;

    uint32_t stop_idle_bg = dark ? rgb(78, 44, 48) : rgb(248, 224, 226);
    uint32_t stop_idle_fg = dark ? rgb(210, 120, 126) : rgb(185, 70, 78);
    draw_btn(hdc, bx0, by, bw1, 38, 38, bs1, 0,
             (g_live_active || g_analyzing) ? pal->sec_bg : pal->primary_bg, pal->primary_hov, pal->primary_bg, 0,
             (g_live_active || g_analyzing) ? pal->muted : rgb(255, 255, 255), g_fnt_bold, ACT_LIVE_START, 0, 0, !g_live_active && !g_analyzing);
    draw_btn(hdc, bx0 + bw1 + 10, by, bw2, 38, 38, bs2, 0,
             g_live_active ? pal->coral : stop_idle_bg, pal->coral, pal->coral, 0,
             g_live_active ? rgb(255, 255, 255) : stop_idle_fg, g_fnt_bold, ACT_LIVE_STOP, 0, 0, g_live_active && !g_analyzing);
    draw_btn(hdc, bx0 + bw1 + bw2 + 20, by, bw3, 38, 38, bs3, 0,
             pal->sec_bg, pal->sec_hov, pal->sec_bg, 0, g_analyzing ? pal->muted : pal->text, g_fnt_bold, ACT_LIVE_BACK, 0, 0, !g_analyzing);
    y += 180;

    /* 3. Dual Real-Time Charts Matching GTK4 _draw_live_charts */
    int y_unscrolled = y + (int)g_scroll_y;
    int ch = H - y_unscrolled - 16;
    if (ch < 340) ch = 340;
    gdi_elevated_card(hdc, mx, y, mw, ch, 12, pal->chart_bg, pal->card_border, 1);

    int ml = 60, mr = 20, mt = 28, mb = 24;
    int pw = mw - ml - mr;
    int half = (ch - 14) / 2;
    int ph1 = half - mt - mb;
    int px0 = mx + ml, py1 = y + mt;

    double t_end = (g_live_hist_n > 0) ? g_live_hist[g_live_hist_n - 1].t : 12.0;
    double t_start = (t_end > 12.0) ? (t_end - 12.0) : 0.0;
    double t_span = (t_end - t_start > 12.0) ? (t_end - t_start) : 12.0;

    /* Pitch bands + labels matching Linux */
    const double f_lo = 60.0, f_hi = 340.0;
    const struct { double lo, hi; uint32_t col; int k; } lbands[3] = {
        {175.0, 260.0, pal->female,  U_BAND_F},
        {150.0, 175.0, pal->overlap, U_BAND_N},
        {85.0,  150.0, pal->male,    U_BAND_M}
    };
    for (int b = 0; b < 3; ++b) {
        int by1 = py1 + (int)(ph1 * (1.0 - (lbands[b].hi - f_lo) / (f_hi - f_lo)));
        int by2 = py1 + (int)(ph1 * (1.0 - (lbands[b].lo - f_lo) / (f_hi - f_lo)));
        gdi_fill_rect(hdc, px0, by1, pw, by2 - by1, blend_rgb(pal->chart_bg, lbands[b].col, 0.12));
        if (b == 1) {
            int ny = by1 + ((by2 - by1) - 14) / 2;
            gdi_draw_rect_w(hdc, px0 + 8, ny, pw - 16, 15, vga_ui(li, lbands[b].k), g_fnt_small, lbands[b].col, DT_RIGHT | DT_SINGLELINE);
        } else if (b == 2) {
            gdi_text_w(hdc, px0 + 6, by2 - 16, vga_ui(li, lbands[b].k), g_fnt_small, lbands[b].col);
        } else {
            gdi_text_w(hdc, px0 + 6, by1 + 2, vga_ui(li, lbands[b].k), g_fnt_small, lbands[b].col);
        }
    }

    for (int fg = 80; fg <= 320; fg += 60) {
        double gy = (double)py1 + (double)ph1 * (1.0 - ((double)fg - f_lo) / 280.0);
        gdi_line_aa((double)px0, gy, (double)(px0 + pw), gy, pal->grid, 1.0, 0.70);
        char b[16]; snprintf(b, sizeof(b), "%d Hz", fg);
        gdi_text_w(hdc, mx + 8, (int)gy - 6, b, g_fnt_small, pal->muted);
    }

    double px_prev = 0.0, py_prev = 0.0, t_prev = 0.0, f_prev = 0.0;
    int has_prev = 0;
    for (int i = 0; i < g_live_hist_n; ++i) {
        if (g_live_hist[i].t < t_start) continue;
        double xx = (double)px0 + (double)pw * (g_live_hist[i].t - t_start) / t_span;
        double eh = vga_clamp(g_live_hist[i].rms * 3.5, 0.0, 1.0) * ((double)ph1 * 0.25);
        if (eh > 1.0) gdi_line_aa(xx, (double)(py1 + ph1), xx, (double)(py1 + ph1) - eh, blend_rgb(pal->chart_bg, pal->mint, 0.30), 2.5, 0.85);
        double f0 = g_live_hist[i].f0;
        if (f0 >= 60.0 && f0 <= 340.0) {
            double yy = (double)py1 + (double)ph1 * (1.0 - (f0 - f_lo) / 280.0);
            uint32_t col = (f0 >= 170.0) ? pal->female : ((f0 <= 150.0) ? pal->male : pal->overlap);
            if (has_prev && (g_live_hist[i].t - t_prev) <= 0.35 && fabs(f0 - f_prev) < 60.0) {
                gdi_line_aa(px_prev, py_prev, xx, yy, col, 2.3, 0.96);
            } else {
                gdi_circle_f(xx, yy, 2.5, col, col, 0.0, 0.96);
            }
            px_prev = xx; py_prev = yy; t_prev = g_live_hist[i].t; f_prev = f0; has_prev = 1;
        } else {
            has_prev = 0;
        }
    }
    const char *lp_title = vga_ui(li, U_CHART_LIVE_F0);
    int lt_title_w = gdi_measure_text_w(hdc, lp_title, g_fnt_small) + 12;
    if (lt_title_w > pw / 2) lt_title_w = pw / 2;
    gdi_draw_rect_w(hdc, px0, y + 6, lt_title_w, 16, lp_title, g_fnt_small, pal->text, DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS);
    if (g_live_snap.f0_median > 0.0) {
        char cur_s[48], vtl_s[32], now_s[112], nt[16];
        if (g_live_snap.cur_f0 > 0.0) {
            vga_hz_to_note(g_live_snap.cur_f0, nt, sizeof(nt));
            snprintf(cur_s, sizeof(cur_s), "%.0f Hz (%s)", g_live_snap.cur_f0, nt);
        } else {
            snprintf(cur_s, sizeof(cur_s), "—");
        }
        if (g_live_snap.vtl_cm > 0.0) snprintf(vtl_s, sizeof(vtl_s), "  |  VTL: %.1f cm", g_live_snap.vtl_cm);
        else vtl_s[0] = '\0';
        snprintf(now_s, sizeof(now_s), "Now: %s  |  Med: %.1f Hz%s", cur_s, g_live_snap.f0_median, vtl_s);
        int now_x = px0 + lt_title_w;
        int now_w = (px0 + pw) - now_x - 4;
        if (now_w > 60) gdi_draw_rect_w(hdc, now_x, y + 6, now_w, 16, now_s, g_fnt_small, pal->mint, DT_RIGHT | DT_SINGLELINE | DT_END_ELLIPSIS);
    }

    /* Bottom Half: Rolling % Female + 75% F / 75% M Grid Lines + Per-Frame Scatter Dots */
    int py2 = y + half + 14 + mt;
    int ph2 = (y + ch - py2 - mb);
    if (ph2 < 40) ph2 = 40;
    gdi_fill_rect(hdc, px0, py2, pw, ph2 / 2, blend_rgb(pal->chart_bg, pal->female, 0.10));
    gdi_fill_rect(hdc, px0, py2 + ph2 / 2, pw, ph2 - ph2 / 2, blend_rgb(pal->chart_bg, pal->male, 0.10));

    const struct { int pct; const char *lbl; } pgrids[5] = {
        {100, "100% F"}, {75, "75% F"}, {50, "50%"}, {25, "75% M"}, {0, "100% M"}
    };
    for (int g = 0; g < 5; ++g) {
        int pg = pgrids[g].pct;
        double yp = (double)py2 + (double)ph2 * (1.0 - (double)pg / 100.0);
        if (pg == 50) gdi_dashed_line(hdc, px0, (int)yp, px0 + pw, (int)yp, pal->grid);
        else gdi_line_aa((double)px0, yp, (double)(px0 + pw), yp, pal->grid, 1.0, 0.55);
        gdi_text_w(hdc, mx + 8, (int)yp - 6, pgrids[g].lbl, g_fnt_small, pal->muted);
    }

    double lx = 0.0, ly = 0.0, lf_prev = 50.0;
    int has_p = 0;
    for (int i = 0; i < g_live_hist_n; ++i) {
        if (g_live_hist[i].t < t_start) continue;
        double xx = (double)px0 + (double)pw * (g_live_hist[i].t - t_start) / t_span;
        double yy = (double)py2 + (double)ph2 * (1.0 - vga_clamp(g_live_hist[i].f_pct / 100.0, 0.0, 1.0));
        if (has_p) {
            double mid_f = 0.5 * (lf_prev + g_live_hist[i].f_pct);
            uint32_t seg_c = (mid_f >= 60.0) ? pal->female : ((mid_f <= 40.0) ? pal->male : pal->purple_txt);
            gdi_line_aa(lx, ly, xx, yy, seg_c, 2.3, 0.95);
        }
        if (g_live_hist[i].inst_pct >= 0.0) {
            double sy = (double)py2 + (double)ph2 * (1.0 - vga_clamp(g_live_hist[i].inst_pct / 100.0, 0.0, 1.0));
            gdi_circle_f(xx, sy, 2.3, pal->mint, pal->mint, 0.0, 0.55);
        }
        lx = xx; ly = yy; lf_prev = g_live_hist[i].f_pct; has_p = 1;
    }
    gdi_text_w(hdc, px0, y + half + 18, vga_ui(li, U_CHART_LIVE_PROB), g_fnt_small, pal->text);
    g_hit_clip_on = 0;
    vga_clip_pop(hdc, sv_live, 1, g_header_h, W - 1, H - 1);
    int end_y = y_unscrolled + ch + 14;
    g_scroll_max = (end_y > H) ? (double)(end_y - H) : 0.0;
    if (g_scroll_y > g_scroll_max) g_scroll_y = g_scroll_max;
}

static __attribute__((noinline)) void paint_prompt_popover(VgaCtx hdc, int W, int H, const ThemePal *pal, int li) {
    (void)li;
    int mw = (W - 44 > 1160) ? 1160 : (W - 44);
    int mx = (W - mw) / 2;
    int pw = (mw - 28 < 380) ? (mw - 28) : 380;
    int px = mx + mw - pw - 14;
    if (px < 12) px = 12;
    int ph = 18 + 4 * 38;
    int py = g_prompt_btn_y;
    if (py + ph > H - 8) py = H - ph - 8;
    if (py < g_header_h + 6) py = g_header_h + 6;
    int dark = (strcmp(g_theme, "dark") == 0);

    add_hit(0, 0, W, H, ACT_CLOSE_PROMPT_MENU, 0, 0);
    gdi_card_shadow(hdc, px, py, pw, ph, 14, dark);
    gdi_round_rect(hdc, px, py, pw, ph, 14, pal->card_bg, pal->card_border, 1);
    add_hit(px, py, pw, ph, ACT_NONE, 0, 0);

    for (int i = 0; i < 4; ++i) {
        int ry = py + 8 + i * 38;
        int sel = (g_prompt_idx == i);
        int idx = add_hit(px + 8, ry, pw - 16, 34, ACT_LIVE_PROMPT, i, 0);
        int hov = (idx >= 0 && g_hover_idx == idx);
        if (hov || sel) {
            gdi_round_rect(hdc, px + 8, ry, pw - 16, 34, 10, hov ? pal->sec_hov : pal->sec_bg, pal->sec_bg, 0);
        }
        char row_s[128];
        if (sel) snprintf(row_s, sizeof(row_s), "%s   ✓", vga_get_passage_title(g_lang, i));
        else snprintf(row_s, sizeof(row_s), "%s", vga_get_passage_title(g_lang, i));
        gdi_draw_rect_w(hdc, px + 18, ry, pw - 36, 34, row_s, sel ? g_fnt_bold : g_fnt_body,
                        sel ? pal->text : pal->muted, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    }
}

static void fmt_hz_opt(double val, const char *na_s, char *out, int cap) {
    if (val > 0.0) snprintf(out, (size_t)cap, "%.0f Hz", val);
    else snprintf(out, (size_t)cap, "%s", na_s);
}

static const char *const VGA_DET_KEYS[14][VGA_NUM_LANGS] = {
    { "Format / Codec", "Format / Codec", "Formato / Códec", "Format / Codec", "Formato / Codec", "Formato / Codec", "Formaat / Codec", "Format / Kodek", "Формат / Кодек", "形式 / コーデック" },
    { "Duration & Voiced Speech", "Dauer & erkannte Sprache", "Duración y voz activa", "Durée & parole voisée", "Durata e voce attiva", "Duração e fala ativa", "Duur & spraak", "Czas i mowa", "Длительность и речь", "再生時間と有声音" },
    { "Effective Bandwidth & SNR", "Bandbreite & Rauschabstand", "Ancho de banda y SNR", "Bande passante & RSB", "Banda e rapporto SNR", "Largura de banda e SNR", "Bandbreedte & SNR", "Pasmo i SNR", "Полоса и SNR", "有効帯域幅とSNR" },
    { "Peak / RMS / Clipping", "Pegel / RMS / Übersteuerung", "Pico / RMS / Saturación", "Crête / RMS / Écrêtage", "Picco / RMS / Clipping", "Pico / RMS / Ceifamento", "Piek / RMS / Clipping", "Szczyt / RMS / Przester", "Пик / RMS / Клиппинг", "ピーク / RMS / 音割れ" },
    { "Processing Engine", "Rechenkern", "Motor de cálculo", "Moteur d'analyse", "Motore di elaborazione", "Motor de cálculo", "Rekenkern", "Silnik obliczeń", "Движок обработки", "解析エンジン" },
    { "Modal Pitch (Median / Mean)", "Tonhöhe F0 (Median / Mittel)", "Tono F0 (Mediana / Media)", "Hauteur F0 (Médiane / Moy.)", "Tono F0 (Mediana / Media)", "Tom F0 (Mediana / Média)", "Grondtoon F0 (Med. / Gem.)", "Ton F0 (Mediana / Średnia)", "Тон F0 (Медиана / Сред.)", "基本音高 F0 (中央値 / 平均)" },
    { "Intonation Spread (SD)", "Tonhöhen-Streuung (SD)", "Dispersión tonal (DE)", "Écart d'intonation (ET)", "Variazione tono (DS)", "Dispersão tonal (DP)", "Intonatiespreiding (SD)", "Rozrzut intonacji (SD)", "Разброс тона (SD)", "音高のばらつき (SD)" },
    { "Pitch Range (Min · P10–P90 · Max)", "Spanne (Min · P10–P90 · Max)", "Rango (Mín · P10–P90 · Máx)", "Plage (Min · P10–P90 · Max)", "Gamma (Min · P10–P90 · Max)", "Faixa (Mín · P10–P90 · Máx)", "Bereik (Min · P10–P90 · Max)", "Zakres (Min · P10–P90 · Max)", "Диапазон (Min · P10–P90 · Max)", "音高範囲 (最小 · P10–P90 · 最大)" },
    { "Core IQR (P25–P75)", "Kernbereich IQR (P25–P75)", "Rango central IQR (P25–P75)", "Cœur IQR (P25–P75)", "Nucleo IQR (P25–P75)", "Núcleo IQR (P25–P75)", "Kern IQR (P25–P75)", "Rdzeń IQR (P25–P75)", "Ядро IQR (P25–P75)", "中心四分位範囲 (P25–P75)" },
    { "Stability (Jitter / Shimmer / Fry)", "Stabilität (Jitter / Shimmer / Fry)", "Estabilidad (Jitter / Shimmer / Fry)", "Stabilité (Jitter / Shimmer / Fry)", "Stabilità (Jitter / Shimmer / Fry)", "Estabilidade (Jitter / Shimmer / Fry)", "Stabiliteit (Jitter / Shimmer / Fry)", "Stabilność (Jitter / Shimmer / Fry)", "Стабильность (Jitter / Shimmer / Fry)", "発声安定性 (Jitter / Shimmer / Fry)" },
    { "Formants F1–F4", "Formanten F1–F4", "Formantes F1–F4", "Formants F1–F4", "Formanti F1–F4", "Formantes F1–F4", "Formanten F1–F4", "Formanty F1–F4", "Форманты F1–F4", "フォルマント F1–F4" },
    { "Vocal Tract Length (VTL / ΔF)", "Stimmtrakt-Länge (VTL / ΔF)", "Longitud tracto vocal (VTL / ΔF)", "Conduit vocal (VTL / ΔF)", "Lunghezza tratto vocale (VTL / ΔF)", "Comprimento trato vocal (VTL / ΔF)", "Spraakkanaal-lengte (VTL / ΔF)", "Długość traktu (VTL / ΔF)", "Длина речевого тракта (VTL / ΔF)", "推定声道長 (VTL / ΔF)" },
    { "Glottal Softness (H1–H2 / HNR)", "Stimmquelle (H1–H2 / HNR)", "Fuente glótica (H1–H2 / HNR)", "Douceur glottique (H1–H2 / HNR)", "Sorgente glottica (H1–H2 / HNR)", "Fonte glótica (H1–H2 / HNR)", "Stembron (H1–H2 / HNR)", "Źródło krtaniowe (H1–H2 / HNR)", "Мягкость смыкания (H1–H2 / HNR)", "声帯柔らかさ (H1–H2 / HNR)" },
    { "Sibilant 'S' Centroid / Peak", "S-Laut Schwerpunkt / Spitze", "Sibilante 'S' Centro / Pico", "Sifflante 'S' Centroïde / Pic", "Sibilante 'S' Centro / Picco", "Sibilante 'S' Centro / Pico", "Sisklank 'S' Zwaartepunt / Piek", "Spółgłoska 'S' Środek / Szczyt", "Сибилянт «С» Центр / Пик", "サ行擦過音 'S' 重心 / ピーク" }
};

static void fmt_detail_row(int card_id, int row_idx, int li, char *k, int kcap, char *v, int vcap) {
    const char *na_s = vga_ui(li, U_NA);
    k[0] = '\0'; v[0] = '\0';
    if (card_id == 0) {
        if (row_idx < 5) snprintf(k, (size_t)kcap, "%s", VGA_DET_KEYS[row_idx][li]);
        else snprintf(k, (size_t)kcap, "%s", vga_desk_str(li, DS_NOISE_FILTER_ON));
        if (row_idx == 0) {
            char brs[24];
            if (g_res.bit_rate > 0) snprintf(brs, sizeof(brs), "%d kbps", g_res.bit_rate / 1000);
            else snprintf(brs, sizeof(brs), "--");
            snprintf(v, (size_t)vcap, "%s / %s  (%d Hz, %d ch, %s)", g_res.format_name, g_res.codec, g_res.orig_sr, g_res.orig_ch, brs);
        } else if (row_idx == 1) {
            snprintf(v, (size_t)vcap, "%.2fs  (%s %.2fs / %d)", g_res.total_duration_s, vga_ui(li, U_VOICED_WORD), g_res.voiced_duration_s, g_res.voiced_frames_total);
        } else if (row_idx == 2) {
            snprintf(v, (size_t)vcap, "~%d Hz  |  SNR %.1f dB", g_res.effective_bandwidth_hz, g_res.snr_db);
        } else if (row_idx == 3) {
            snprintf(v, (size_t)vcap, "%.1f dBFS / %.1f dBFS  (Gain %+.1f dB, Clip %.3f%%)",
                     g_res.orig_peak_dbfs, g_res.orig_rms_dbfs, g_res.gain_applied_db, g_res.clipped_pct);
        } else if (row_idx == 4) {
            snprintf(v, (size_t)vcap, "Native Compiled C (Standalone)  (%.1f ms)", g_last_proc_ms);
        } else {
            snprintf(v, (size_t)vcap, "%s", VGA_DIAG_NOISE_REDUCED[li]);
        }
        return;
    }
    int key_idx = 5 + row_idx;
    if (key_idx >= 5 && key_idx < 14) {
        snprintf(k, (size_t)kcap, "%s", VGA_DET_KEYS[key_idx][li]);
    }

    if (row_idx == 0) {
        char note[16];
        vga_hz_to_note(g_res.f0_median, note, sizeof(note));
        snprintf(v, (size_t)vcap, "%.1f Hz (%s)  /  %.1f Hz", g_res.f0_median, note, g_res.f0_mean);
    } else if (row_idx == 1) {
        snprintf(v, (size_t)vcap, "±%.1f Hz  (%.2f st)", g_res.f0_std_hz, g_res.f0_std_st);
    } else if (row_idx == 2) {
        snprintf(v, (size_t)vcap, "%.1f  ·  %.1f–%.1f  ·  %.1f Hz", g_res.f0_min, g_res.f0_p10, g_res.f0_p90, g_res.f0_max);
    } else if (row_idx == 3) {
        snprintf(v, (size_t)vcap, "%.1f – %.1f Hz", g_res.f0_p25, g_res.f0_p75);
    } else if (row_idx == 4) {
        snprintf(v, (size_t)vcap, "%.2f%%  /  %.2f%%  /  %.1f%%", g_res.jitter_local_pct, g_res.shimmer_local_pct, g_res.vocal_fry_pct);
    } else if (row_idx == 5) {
        char s1[20], s1o[20], s2[20], s3[20], s4[20];
        fmt_hz_opt(g_res.f1_median, na_s, s1, sizeof(s1));
        fmt_hz_opt(g_res.f1_open_median, na_s, s1o, sizeof(s1o));
        fmt_hz_opt(g_res.f2_median, na_s, s2, sizeof(s2));
        fmt_hz_opt(g_res.f3_median, na_s, s3, sizeof(s3));
        fmt_hz_opt(g_res.f4_median, na_s, s4, sizeof(s4));
        snprintf(v, (size_t)vcap, "F1=%s (Open %s)  ·  F2=%s  ·  F3=%s  ·  F4=%s", s1, s1o, s2, s3, s4);
    } else if (row_idx == 6) {
        char vtls[24], dfs[20];
        if (g_res.vtl_cm > 0.0) snprintf(vtls, sizeof(vtls), "%.2f cm", g_res.vtl_cm);
        else snprintf(vtls, sizeof(vtls), "%s", na_s);
        fmt_hz_opt(g_res.delta_f_hz, na_s, dfs, sizeof(dfs));
        snprintf(v, (size_t)vcap, "%s  |  ΔF=%s  (%d)", vtls, dfs, g_res.clean_vowel_frames);
    } else if (row_idx == 7) {
        char hs[24], hnrs[24];
        if (g_res.has_h1_h2) snprintf(hs, sizeof(hs), "%+.2f dB", g_res.h1_h2_median_db);
        else snprintf(hs, sizeof(hs), "%s", na_s);
        if (g_res.hnr_median_db > -90.0) snprintf(hnrs, sizeof(hnrs), "%.1f dB", g_res.hnr_median_db);
        else snprintf(hnrs, sizeof(hnrs), "%s", na_s);
        snprintf(v, (size_t)vcap, "H1–H2 %s  |  HNR %s", hs, hnrs);
    } else {
        char sc[20], sp[20];
        fmt_hz_opt(g_res.sibilant_cog_hz, na_s, sc, sizeof(sc));
        fmt_hz_opt(g_res.sibilant_peak_hz, na_s, sp, sizeof(sp));
        snprintf(v, (size_t)vcap, "%s  /  %s  (%d)", sc, sp, g_res.sibilant_frames);
    }
}

static __attribute__((noinline)) int paint_details_tab(VgaCtx hdc, int mx, int mw, int y, int H, const ThemePal *pal, int li) {
    int is_copied = (vga_now_ms() < g_copied_until_ms);
    const char *cbtn_s = vga_ui(li, is_copied ? U_COPIED : U_COPY_REPORT);
    int cbw = gdi_measure_text_w(hdc, cbtn_s, g_fnt_bold) + 32;
    if (cbw < 160) cbw = 160;
    if (cbw > 240) cbw = 240;
    if (g_analysis_date[0]) {
        char dbuf[72];
        snprintf(dbuf, sizeof(dbuf), "%s: %s", vga_ui(li, U_RPT_DATE), g_analysis_date);
        gdi_draw_rect_w(hdc, mx + 6, y, mw - cbw - 24, 34, dbuf, g_fnt_small, pal->muted, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    }
    draw_btn(hdc, mx + mw - cbw, y, cbw, 34, 8, cbtn_s, 0,
             is_copied ? pal->green_bg : pal->sec_bg, pal->sec_hov,
             is_copied ? pal->green : pal->card_border, 1,
             is_copied ? pal->green : pal->text, g_fnt_bold, ACT_COPY_REPORT, 0, 0, 1);
    y += 42;

    uint32_t row_even = blend_rgb(pal->card_bg, pal->win_bg, 0.48);
    int lw = (int)(mw * 0.36);
    if (lw < 180) lw = 180;
    if (lw > 340) lw = 340;
    int vx = mx + 24 + lw;
    int vw = mw - 42 - lw;
    if (vw < 120) vw = 120;

    const int card_rows[2] = {g_res.noise_reduced ? 6 : 5, 9};
    for (int cid = 0; cid < 2; ++cid) {
        int n = card_rows[cid];
        int total_rows_h = 0;
        char kbuf[96], vbuf[160];
        for (int r = 0; r < n; ++r) {
            fmt_detail_row(cid, r, li, kbuf, sizeof(kbuf), vbuf, sizeof(vbuf));
            int vh = gdi_measure_wrapped_h(hdc, vbuf, vw, g_fnt_bold);
            int rh = (vh + 10 > 28) ? (vh + 10) : 28;
            total_rows_h += rh;
        }
        int card_h = 46 + total_rows_h + 12;
        if (y + card_h >= g_header_h && y <= H) {
            gdi_elevated_card(hdc, mx, y, mw, card_h, 14, pal->card_bg, pal->card_border, 1);
            const char *ctitle = vga_ui(li, (cid == 0) ? U_DET_SEC1 : U_DET_SEC2);
            gdi_text_w(hdc, mx + 18, y + 14, ctitle, g_fnt_title, pal->text);

            int ry = y + 42;
            for (int r = 0; r < n; ++r) {
                fmt_detail_row(cid, r, li, kbuf, sizeof(kbuf), vbuf, sizeof(vbuf));
                int vh = gdi_measure_wrapped_h(hdc, vbuf, vw, g_fnt_bold);
                int rh = (vh + 10 > 28) ? (vh + 10) : 28;
                if (ry + rh >= g_header_h && ry <= H) {
                    if (r % 2 == 0) gdi_round_rect(hdc, mx + 14, ry, mw - 28, rh - 1, 6, row_even, row_even, 0);
                    gdi_draw_rect_w(hdc, mx + 22, ry + 5, lw - 8, rh - 8, kbuf, g_fnt_body, pal->muted, DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS);
                    gdi_draw_rect_w(hdc, vx, ry + 5, vw, rh - 8, vbuf, g_fnt_bold, pal->text, DT_RIGHT | DT_WORDBREAK);
                }
                ry += rh;
            }
        }
        y += card_h + 12;
    }

    /* Card 3: Structured Timeline Segment Breakdown Table */
    int n_seg = g_res.n_segments;
    int seg_card_h = (n_seg > 0) ? (82 + n_seg * 28 + 14) : 106;
    if (y + seg_card_h >= g_header_h && y <= H) {
        gdi_elevated_card(hdc, mx, y, mw, seg_card_h, 14, pal->card_bg, pal->card_border, 1);
        gdi_text_w(hdc, mx + 18, y + 14, vga_ui(li, U_DET_SEC3), g_fnt_title, pal->text);

        int tw = mw - 28;
        int tx = mx + 14;
        int c0w = (tw * 14) / 100, c1w = (tw * 10) / 100, c2w = (tw * 15) / 100;
        int c3w = (tw * 14) / 100, c5w = (tw * 16) / 100;
        int c4w = tw - (c0w + c1w + c2w + c3w + c5w);
        int cx0 = tx, cx1 = cx0 + c0w, cx2 = cx1 + c1w, cx3 = cx2 + c2w, cx4 = cx3 + c3w, cx5 = cx4 + c4w;

        int hy = y + 44;
        uint32_t hdr_bg = blend_rgb(pal->card_bg, pal->primary_bg, 0.14);
        gdi_round_rect(hdc, tx, hy, tw, 30, 8, hdr_bg, pal->card_border, 1);
        gdi_draw_rect_w(hdc, cx0 + 10, hy, c0w - 10, 30, vga_ui(li, U_COL_WIN), g_fnt_small, pal->text, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
        gdi_draw_rect_w(hdc, cx1, hy, c1w, 30, "RMS", g_fnt_small, pal->text, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        gdi_draw_rect_w(hdc, cx2, hy, c2w, 30, vga_ui(li, U_COL_F0), g_fnt_small, pal->text, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        gdi_draw_rect_w(hdc, cx3, hy, c3w, 30, vga_ui(li, U_COL_HNR), g_fnt_small, pal->text, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        gdi_draw_rect_w(hdc, cx4, hy, c4w, 30, vga_ui(li, U_COL_FMT), g_fnt_small, pal->text, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        gdi_draw_rect_w(hdc, cx5, hy, c5w, 30, vga_ui(li, U_COL_LOCF), g_fnt_small, pal->text, DT_CENTER | DT_VCENTER | DT_SINGLELINE);

        if (n_seg <= 0) {
            gdi_draw_rect_w(hdc, tx + 12, hy + 38, tw - 24, 24,
                            vga_ui(li, U_DET_NOSEG),
                            g_fnt_body, pal->muted, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        } else {
            int ry = hy + 34;
            double cur_ps = (g_play_n > 0) ? vga_get_play_pos_s() : -1.0;
            for (int i = 0; i < n_seg; ++i) {
                if (ry + 28 >= g_header_h && ry <= H) {
                    const VgaTimelineSeg *s = &g_res.segments[i];
                    int s_idx = (g_play_n > 0) ? add_hit(tx, ry, tw, 27, ACT_SEEK_SEGMENT, i, 0) : -1;
                    int s_hov = (s_idx >= 0 && g_hover_idx == s_idx);
                    int s_act = ((g_playing || cur_ps > 0.015) && cur_ps >= s->t_start && cur_ps < s->t_end);
                    if (s_act) {
                        gdi_round_rect(hdc, tx, ry, tw, 27, 6, blend_rgb(pal->card_bg, pal->mint, 0.16), pal->mint, 1);
                    } else if (s_hov) {
                        gdi_round_rect(hdc, tx, ry, tw, 27, 6, pal->sec_hov, pal->primary_bg, 1);
                    } else if (i % 2 == 0) {
                        gdi_round_rect(hdc, tx, ry, tw, 27, 6, row_even, row_even, 0);
                    }

                    char b_win[40], b_rms[16], b_f0[24], b_hnr[24], b_fmt[56], b_loc[16];
                    snprintf(b_win, sizeof(b_win), "%s%.1f–%.1fs", (s_act || s_hov) ? "▶ " : "", s->t_start, s->t_end);
                    snprintf(b_rms, sizeof(b_rms), "%.3f", s->rms);
                    if (s->f0_median > 0.0) snprintf(b_f0, sizeof(b_f0), "%.1f Hz", s->f0_median);
                    else snprintf(b_f0, sizeof(b_f0), "--");
                    if (s->hnr_median > -90.0) snprintf(b_hnr, sizeof(b_hnr), "%.1f dB", s->hnr_median);
                    else snprintf(b_hnr, sizeof(b_hnr), "--");

                    char fs1[12], fs2[12], fs3[12], fs4[12];
                    if (s->f1 > 0.0) snprintf(fs1, sizeof(fs1), "%.0f", s->f1); else snprintf(fs1, sizeof(fs1), "--");
                    if (s->f2 > 0.0) snprintf(fs2, sizeof(fs2), "%.0f", s->f2); else snprintf(fs2, sizeof(fs2), "--");
                    if (s->f3 > 0.0) snprintf(fs3, sizeof(fs3), "%.0f", s->f3); else snprintf(fs3, sizeof(fs3), "--");
                    if (s->f4 > 0.0) snprintf(fs4, sizeof(fs4), "%.0f", s->f4); else snprintf(fs4, sizeof(fs4), "--");
                    snprintf(b_fmt, sizeof(b_fmt), "%s / %s / %s / %s", fs1, fs2, fs3, fs4);

                    gdi_draw_rect_w(hdc, cx0 + 10, ry, c0w - 10, 27, b_win, g_fnt_bold, (s_act || s_hov) ? pal->mint : pal->text, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
                    gdi_draw_rect_w(hdc, cx1, ry, c1w, 27, b_rms, g_fnt_body, pal->muted, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
                    gdi_draw_rect_w(hdc, cx2, ry, c2w, 27, b_f0, g_fnt_bold, (s->f0_median > 0.0) ? pal->text : pal->muted, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
                    gdi_draw_rect_w(hdc, cx3, ry, c3w, 27, b_hnr, g_fnt_body, (s->hnr_median > -90.0) ? pal->text : pal->muted, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
                    gdi_draw_rect_w(hdc, cx4, ry, c4w, 27, b_fmt, g_fnt_body, pal->text, DT_CENTER | DT_VCENTER | DT_SINGLELINE);

                    uint32_t bg = pal->sec_bg, bdr = pal->card_border, fg = pal->muted;
                    if (s->local_female_pct >= 0.0) {
                        snprintf(b_loc, sizeof(b_loc), "%.1f%%", s->local_female_pct);
                        if (s->local_female_pct >= 62.0) {
                            bg = pal->female_bg; bdr = pal->female; fg = pal->female;
                        } else if (s->local_female_pct <= 38.0) {
                            bg = pal->male_bg; bdr = pal->male; fg = pal->male;
                        } else {
                            bg = pal->purple_bg; bdr = pal->purple_txt; fg = pal->purple_txt;
                        }
                    } else {
                        snprintf(b_loc, sizeof(b_loc), "--");
                    }
                    int pw = (c5w - 20 < 84) ? (c5w - 12) : 84;
                    int px = cx5 + (c5w - pw) / 2;
                    gdi_round_rect(hdc, px, ry + 3, pw, 21, 18, bg, bdr, 1);
                    gdi_draw_rect_w(hdc, px, ry + 3, pw, 21, b_loc, g_fnt_small, fg, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
                }
                ry += 28;
            }
        }
    }
    return y + seg_card_h + 16;
}

/* 0 = female, 1 = male, 2 = nonbinary */
static int get_effective_profile_mode(void) {
    if (strcmp(g_identity, "female") == 0) return 0;
    if (strcmp(g_identity, "male") == 0) return 1;
    if (strcmp(g_identity, "nonbinary") == 0) return 2;
    if (g_res.male_pct >= 55.0) return 1;
    if (g_res.female_pct >= 55.0) return 0;
    return 2;
}

static __attribute__((noinline)) void draw_overview_radar(
    VgaCtx hdc, int x, int y, int w, int h, const ThemePal *pal, int li
) {
    gdi_radiance_card(hdc, x, y, w, h, 14, pal->card_bg, pal->card_border, 1, pal, 0.72);
    int mode = get_effective_profile_mode();
    int dark = (strcmp(g_theme, "dark") == 0);
    uint32_t poly_col = (mode == 1) ? pal->male
        : ((mode == 2) ? (dark ? rgb(139, 92, 246) : rgb(124, 58, 237)) : pal->female);
    uint32_t glow_col = (mode == 1) ? pal->male_glow : ((mode == 2) ? pal->iris_glow : pal->female_glow);

    gdi_draw_rect_w(hdc, x + 12, y + 10, w - 24, 18,
                    vga_ui(li, U_RADAR_TITLE),
                    g_fnt_title, pal->text, DT_CENTER | DT_SINGLELINE);
    const char *sub_s = (mode == 1)
        ? vga_ui(li, U_RADAR_SUB_M)
        : ((mode == 2) ? vga_ui(li, U_RADAR_SUB_NB) : vga_ui(li, U_RADAR_SUB_F));
    gdi_draw_rect_w(hdc, x + 12, y + 29, w - 24, 15, sub_s, g_fnt_small, pal->muted, DT_CENTER | DT_SINGLELINE);

    int cx = x + w / 2;
    int cy = (h > 250) ? (y + h / 2 + 14) : (y + 142);
    int rad = (w < 336) ? 54 : 64;
    gdi_radial_glow(cx, cy, rad + 30, glow_col, dark ? 0.16 : 0.20);

    double vals[5];
    int valid[5];
    double rx_pts[5], ry_pts[5];
    for (int k = 0; k < 5; ++k) {
        valid[k] = g_res.scores.has_prob[k];
        double pf = g_res.scores.probs[k];
        double rv = 0.08;
        if (!valid[k]) {
            vals[k] = 0.0;
        } else if (mode == 1) {
            vals[k] = 1.0 - pf;
            rv = (vals[k] * g_anim_result_t > 0.10) ? (vals[k] * g_anim_result_t) : 0.10;
        } else if (mode == 2) {
            vals[k] = 1.0 - fabs(pf - 0.5) * 2.0;
            if (vals[k] < 0.0) vals[k] = 0.0;
            rv = (vals[k] * g_anim_result_t > 0.10) ? (vals[k] * g_anim_result_t) : 0.10;
        } else {
            vals[k] = pf;
            rv = (vals[k] * g_anim_result_t > 0.10) ? (vals[k] * g_anim_result_t) : 0.10;
        }
        double ang = -M_PI * 0.5 + k * (2.0 * M_PI / 5.0);
        rx_pts[k] = (double)cx + 0.5 + (double)rad * rv * cos(ang);
        ry_pts[k] = (double)cy + 0.5 + (double)rad * rv * sin(ang);
    }

    /* Smooth anti-aliased soft interior tint + crisp neutral grid rings */
    gdi_fill_polygon_aa(rx_pts, ry_pts, 5, poly_col, 0.28);

    for (int ring = 1; ring <= 4; ++ring) {
        double rf = (double)rad * ((double)ring * 0.25);
        double px0 = 0.0, py0 = 0.0, fx0 = 0.0, fy0 = 0.0;
        uint32_t gcol = (ring == 4) ? pal->muted : pal->grid;
        for (int k = 0; k < 5; ++k) {
            double ang = -M_PI * 0.5 + k * (2.0 * M_PI / 5.0);
            double vx = (double)cx + 0.5 + rf * cos(ang);
            double vy = (double)cy + 0.5 + rf * sin(ang);
            if (k == 0) { fx0 = vx; fy0 = vy; }
            else gdi_line_aa(px0, py0, vx, vy, gcol, (ring == 2) ? 1.2 : 1.0, (ring == 2) ? 0.92 : 0.80);
            px0 = vx; py0 = vy;
        }
        gdi_line_aa(px0, py0, fx0, fy0, gcol, (ring == 2) ? 1.2 : 1.0, (ring == 2) ? 0.92 : 0.80);
    }
    for (int k = 0; k < 5; ++k) {
        double ang = -M_PI * 0.5 + k * (2.0 * M_PI / 5.0);
        gdi_line_aa((double)cx + 0.5, (double)cy + 0.5,
                    (double)cx + 0.5 + (double)rad * cos(ang),
                    (double)cy + 0.5 + (double)rad * sin(ang), pal->grid, 1.0, 0.80);
    }

    /* Dual-pass glowing profile polygon outline & vertices */
    for (int k = 0; k < 5; ++k) {
        int nk = (k + 1) % 5;
        gdi_line_aa(rx_pts[k], ry_pts[k], rx_pts[nk], ry_pts[nk], poly_col, 5.0, 0.22);
        gdi_line_aa(rx_pts[k], ry_pts[k], rx_pts[nk], ry_pts[nk], poly_col, 2.2, 0.98);
    }
    for (int k = 0; k < 5; ++k) {
        if (valid[k]) gdi_circle_f(rx_pts[k], ry_pts[k], 6.0, poly_col, poly_col, 0.0, 0.26);
        gdi_circle_f(rx_pts[k], ry_pts[k], 3.5, valid[k] ? pal->needle : pal->muted, poly_col, valid[k] ? 1.8 : 0.0, 1.0);
    }

    static const int ax_keys[5] = {U_AX_PITCH, U_AX_VTL, U_AX_VOWEL, U_AX_SOFT, U_AX_SIB};
    for (int k = 0; k < 5; ++k) {
        double ang = -M_PI * 0.5 + k * (2.0 * M_PI / 5.0);
        int lr = rad + 16;
        int lx = cx + (int)(lr * cos(ang));
        int ly = cy + (int)(lr * sin(ang));
        char lbl[52], pct_s[16];
        if (valid[k]) snprintf(pct_s, sizeof(pct_s), "%.0f%%", vals[k] * 100.0);
        else snprintf(pct_s, sizeof(pct_s), "--");
        if (k == 0) {
            snprintf(lbl, sizeof(lbl), "%s %s", vga_ui(li, ax_keys[k]), pct_s);
            gdi_draw_rect_w(hdc, cx - 90, ly - 12, 180, 16, lbl, g_fnt_small, pal->text, DT_CENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
        } else if (cos(ang) > 0.25) {
            snprintf(lbl, sizeof(lbl), "%s\n%s", vga_ui(li, ax_keys[k]), pct_s);
            int rw_l = (x + w - 6) - (lx - 4);
            if (rw_l < 60) rw_l = 60;
            gdi_draw_rect_w(hdc, lx - 4, ly - 15, rw_l, 32, lbl, g_fnt_small, pal->text, DT_LEFT | DT_WORDBREAK);
        } else {
            snprintf(lbl, sizeof(lbl), "%s\n%s", vga_ui(li, ax_keys[k]), pct_s);
            int lw_l = (lx + 4) - (x + 6);
            if (lw_l < 60) lw_l = 60;
            gdi_draw_rect_w(hdc, x + 6, ly - 15, lw_l, 32, lbl, g_fnt_small, pal->text, DT_RIGHT | DT_WORDBREAK);
        }
    }

    if (!any_modal_open() && g_mouse_x >= x && g_mouse_x <= x + w && g_mouse_y >= y && g_mouse_y <= y + h) {
        int dx = g_mouse_x - cx, dy = g_mouse_y - cy;
        if (dx * dx + dy * dy <= (rad + 22) * (rad + 22)) {
            char l1[112], l2[112], p_s[5][12];
            for (int k = 0; k < 5; ++k) {
                if (valid[k]) snprintf(p_s[k], sizeof(p_s[k]), "%.0f%%", vals[k] * 100.0);
                else snprintf(p_s[k], sizeof(p_s[k]), "--");
            }
            snprintf(l1, sizeof(l1), "%s %s · %s %s · %s %s",
                     vga_ui(li, ax_keys[0]), p_s[0],
                     vga_ui(li, ax_keys[1]), p_s[1],
                     vga_ui(li, ax_keys[2]), p_s[2]);
            snprintf(l2, sizeof(l2), "%s %s · %s %s",
                     vga_ui(li, ax_keys[3]), p_s[3],
                     vga_ui(li, ax_keys[4]), p_s[4]);
            draw_tooltip_card(hdc, g_mouse_x, g_mouse_y, x + w, y + h, l1, l2, pal);
        }
    }
}

static void append_bullet(char *dst, int cap, const char *line) {
    if (!line || !line[0]) return;
    size_t cur = strlen(dst);
    if ((int)cur >= cap - 8) return;
    snprintf(dst + cur, (size_t)cap - cur, "%s• %s", (cur > 0) ? "\n" : "", line);
}

static void build_observations_text(int li, char *out, int cap) {
    out[0] = '\0';
    int de = (li == 1);
    char tmp[192];
    if (g_res.clipped_pct > 0.5) {
        snprintf(tmp, sizeof(tmp), "%s (%.2f%%)", vga_desk_str(li, DS_WARN_CLIP), g_res.clipped_pct);
        append_bullet(out, cap, tmp);
    }
    if (g_res.snr_db < 10.0) {
        snprintf(tmp, sizeof(tmp), "%s (SNR %.1f dB)", vga_desk_str(li, DS_WARN_SNR), g_res.snr_db);
        append_bullet(out, cap, tmp);
    }
    if (g_res.voiced_duration_s < 1.5) {
        snprintf(tmp, sizeof(tmp), "%s (%.1fs)", vga_desk_str(li, DS_WARN_SHORT), g_res.voiced_duration_s);
        append_bullet(out, cap, tmp);
    }
    if (g_res.effective_bandwidth_hz > 0 && g_res.effective_bandwidth_hz < 7500) {
        snprintf(tmp, sizeof(tmp), "%s (~%d Hz)", vga_desk_str(li, DS_WARN_BW), g_res.effective_bandwidth_hz);
        append_bullet(out, cap, tmp);
    }
    if (g_res.has_bimodal) {
        snprintf(tmp, sizeof(tmp), "Bimodal F0 (D=%.2f): %.0f%% @ %.0f Hz / %.0f%% @ %.0f Hz",
                 g_res.bimodal_d, g_res.bimodal_pct1, g_res.bimodal_hz1, g_res.bimodal_pct2, g_res.bimodal_hz2);
        append_bullet(out, cap, tmp);
    }
    if (g_res.scores.has_prob[0] && g_res.scores.has_prob[1] && fabs(g_res.scores.probs[0] - g_res.scores.probs[1]) >= 0.30) {
        snprintf(tmp, sizeof(tmp),
                 de ? "Abweichung: Tonhöhe %.0f%% W vs. Stimmtrakt %.0f%% W."
                    : "Pitch (%.0f%% F) vs. Resonance (%.0f%% F) diverge.",
                 g_res.scores.probs[0] * 100.0, g_res.scores.probs[1] * 100.0);
        append_bullet(out, cap, tmp);
    }
    if (g_res.octave_corrections_count > 0) {
        snprintf(tmp, sizeof(tmp),
                 de ? "Oktav-Schutz: %d Abschnitt(e) korrigiert." : "Octave-doubling guard corrected %d frame(s).",
                 g_res.octave_corrections_count);
        append_bullet(out, cap, tmp);
    }
    if (!out[0]) {
        append_bullet(out, cap, vga_ui(li, U_OBS_CLEAN));
    }
}

static int measure_pillar_card_h(
    VgaCtx hdc, int i, int cw, const ThemePal *pal, int li, int beg_only
) {
    (void)pal; (void)li;
    vga_build_pillar_text(&g_res, i, g_lang, g_expl,
                          g_sc->name, sizeof(g_sc->name), g_sc->short_n, sizeof(g_sc->short_n),
                          g_sc->status, sizeof(g_sc->status), g_sc->meas, sizeof(g_sc->meas),
                          g_sc->norms, sizeof(g_sc->norms), g_sc->interp, sizeof(g_sc->interp));
    int title_w = cw - 196; if (title_w < 140) title_w = 140;
    int th = gdi_measure_wrapped_h(hdc, g_sc->name, title_w, g_fnt_title);
    int hdr_h = (th > 30) ? (th + 6) : 34;
    int has_p = g_res.scores.has_prob[i];
    double fp = g_res.scores.probs[i] * 100.0;
    const char *tlbl = !has_p ? vga_ui(li, U_NOT_MEASURED)
                              : (fp >= 62.0 ? vga_ui(li, U_LEANS_F)
                                            : (fp <= 38.0 ? vga_ui(li, U_LEANS_M)
                                                          : vga_ui(li, U_NEUTRAL_OV)));
    int pw = gdi_measure_text_w(hdc, tlbl, g_fnt_small) + 18;
    if (pw < 88) pw = 88;
    if (pw > 158) pw = 158;
    int meas_w = cw - pw - 44; if (meas_w < 120) meas_w = 120;
    char meas_full[560];
    snprintf(meas_full, sizeof(meas_full), "%s: %s", vga_ui(li, U_MEASURED), g_sc->meas);
    int mh = gdi_measure_wrapped_h(hdc, meas_full, meas_w, g_fnt_small);
    if (mh < 20) mh = 20;
    int ih = gdi_measure_wrapped_h(hdc, g_sc->interp, cw - 36, g_fnt_body);
    int nh = 0;
    if (!beg_only) {
        char norm_full[560];
        snprintf(norm_full, sizeof(norm_full), "%s: %s", vga_ui(li, U_TYP_RANGE), g_sc->norms);
        nh = gdi_measure_wrapped_h(hdc, norm_full, cw - 36, g_fnt_small) + 6;
    }
    return 14 + hdr_h + 18 + mh + 6 + ih + nh + 14;
}

static void draw_pillar_card(
    VgaCtx hdc, int i, int x, int y, int cw, int ch, const ThemePal *pal, int li, int prof, int beg_only
) {
    static const int target_tabs[5] = {TAB_PITCH, TAB_FORMANTS, TAB_FORMANTS, TAB_DETAILS, TAB_DETAILS};
    vga_build_pillar_text(&g_res, i, g_lang, g_expl,
                          g_sc->name, sizeof(g_sc->name), g_sc->short_n, sizeof(g_sc->short_n),
                          g_sc->status, sizeof(g_sc->status), g_sc->meas, sizeof(g_sc->meas),
                          g_sc->norms, sizeof(g_sc->norms), g_sc->interp, sizeof(g_sc->interp));

    int hidx = add_hit(x, y, cw, ch, ACT_TAB_SELECT, target_tabs[i], 0);
    int hov = (hidx >= 0 && g_hover_idx == hidx);
    int has_p = g_res.scores.has_prob[i];
    double fp = g_res.scores.probs[i] * 100.0;
    uint32_t tcol = !has_p ? pal->muted : (fp >= 62.0 ? pal->female : (fp <= 38.0 ? pal->male : pal->purple_txt));
    uint32_t tbg  = !has_p ? pal->sec_bg : (fp >= 62.0 ? pal->female_bg : (fp <= 38.0 ? pal->male_bg : pal->purple_bg));

    uint32_t c_bg = hov ? blend_rgb(pal->card_bg, pal->sec_hov, 0.45) : pal->card_bg;
    gdi_elevated_card(hdc, x, y, cw, ch, 14, c_bg, hov ? pal->primary_bg : pal->card_border, 1);
    gdi_round_rect(hdc, x + 6, y + 14, 4, ch - 28, 4, has_p ? tcol : pal->grid, has_p ? tcol : pal->grid, 0);

    int title_w = cw - 206; if (title_w < 140) title_w = 140;
    int th = gdi_measure_wrapped_h(hdc, g_sc->name, title_w, g_fnt_title);
    int hdr_h = (th > 30) ? (th + 6) : 34;
    gdi_draw_rect_w(hdc, x + 20, y + 12, title_w, hdr_h + 2, g_sc->name, g_fnt_title, pal->text, DT_LEFT | DT_WORDBREAK);

    const char *tlbl = !has_p ? vga_ui(li, U_NOT_MEASURED)
                              : (fp >= 62.0 ? vga_ui(li, U_LEANS_F)
                                            : (fp <= 38.0 ? vga_ui(li, U_LEANS_M)
                                                          : vga_ui(li, U_NEUTRAL_OV)));

    char sstr[72], wstr[48];
    if (!has_p) {
        snprintf(sstr, sizeof(sstr), "%s  ›", vga_ui(li, U_NA));
        snprintf(wstr, sizeof(wstr), "%s: 0%%", vga_ui(li, U_WEIGHT));
    } else if (prof == 1) {
        snprintf(sstr, sizeof(sstr), "%.1f%% %s  ›", 100.0 - fp, vga_ui(li, U_MALE_W));
        snprintf(wstr, sizeof(wstr), "%s: %.0f%%", vga_ui(li, U_WEIGHT), g_res.scores.norm_weights[i] * 100.0);
    } else if (prof == 2) {
        double nb = 100.0 - fabs(fp - 50.0) * 2.0; if (nb < 0.0) nb = 0.0;
        snprintf(sstr, sizeof(sstr), "%.1f%% %s  ›", nb, vga_ui(li, U_NEUTRAL_W));
        snprintf(wstr, sizeof(wstr), "%s: %.0f%%", vga_ui(li, U_WEIGHT), g_res.scores.norm_weights[i] * 100.0);
    } else {
        snprintf(sstr, sizeof(sstr), "%.1f%% %s  ›", fp, vga_ui(li, U_FEMALE_W));
        snprintf(wstr, sizeof(wstr), "%s: %.0f%%", vga_ui(li, U_WEIGHT), g_res.scores.norm_weights[i] * 100.0);
    }
    gdi_draw_rect_w(hdc, x + cw - 178, y + 11, 160, 18, sstr, g_fnt_bold, has_p ? tcol : pal->muted, DT_RIGHT | DT_SINGLELINE);
    gdi_draw_rect_w(hdc, x + cw - 178, y + 28, 160, 16, wstr, g_fnt_small, pal->muted, DT_RIGHT | DT_SINGLELINE);

    int pbx = x + 18, pbw = cw - 36, pby = y + 14 + hdr_h;
    if (has_p) {
        gdi_draw_f2m_gradient_bar(hdc, pbx, pby, pbw, 10, 5, pal);
        double af = 50.0 + (fp - 50.0) * g_anim_result_t;
        int tx = pbx + (int)(vga_clamp((100.0 - af) / 100.0, 0.01, 0.99) * pbw);
        gdi_round_rect(hdc, tx - 3, pby - 2, 6, 14, 3, pal->needle, pal->needle, 0);
    } else {
        gdi_round_rect(hdc, pbx, pby, pbw, 10, 5, pal->chart_bg, pal->card_border, 1);
    }

    int my_m = pby + 18;
    int pw = gdi_measure_text_w(hdc, tlbl, g_fnt_small) + 18;
    if (pw < 88) pw = 88;
    if (pw > 158) pw = 158;
    int px_pill = x + cw - 18 - pw;
    gdi_round_rect(hdc, px_pill, my_m - 2, pw, 20, 18, tbg, tcol, 1);
    gdi_draw_rect_w(hdc, px_pill, my_m - 2, pw, 20, tlbl, g_fnt_small, tcol, DT_CENTER | DT_VCENTER | DT_SINGLELINE);

    char meas_full[560];
    snprintf(meas_full, sizeof(meas_full), "%s: %s", vga_ui(li, U_MEASURED), g_sc->meas);
    int meas_w = cw - pw - 44; if (meas_w < 120) meas_w = 120;
    int mh = gdi_measure_wrapped_h(hdc, meas_full, meas_w, g_fnt_small);
    if (mh < 20) mh = 20;
    gdi_draw_rect_w(hdc, x + 18, my_m, meas_w, mh + 2, meas_full, g_fnt_small, pal->text, DT_LEFT | DT_WORDBREAK);

    int iy = my_m + mh + 6;
    int ih = gdi_measure_wrapped_h(hdc, g_sc->interp, cw - 36, g_fnt_body);
    gdi_draw_rect_w(hdc, x + 18, iy, cw - 36, ih + 4, g_sc->interp, g_fnt_body, pal->muted, DT_LEFT | DT_WORDBREAK);
    if (!beg_only) {
        char norm_full[560];
        snprintf(norm_full, sizeof(norm_full), "%s: %s", vga_ui(li, U_TYP_RANGE), g_sc->norms);
        gdi_draw_rect_w(hdc, x + 18, iy + ih + 6, cw - 36, ch - (iy + ih + 6 - y) - 6,
                        norm_full, g_fnt_small, pal->muted, DT_LEFT | DT_WORDBREAK);
    }
}

static void paint_kpi_strip(
    VgaCtx hdc, int mx, int mw, int y, const ThemePal *pal,
    const char *const labels[4], const char *const vals[4]
) {
    int cols = (mw >= 700) ? 4 : 2;
    int gap = 10;
    int cw = (mw - (cols - 1) * gap) / cols;
    int ch = 66;
    const uint32_t acc[4] = {pal->female, pal->primary_bg, pal->mint, pal->male};
    for (int i = 0; i < 4; ++i) {
        int col = i % cols, row = i / cols;
        int cx = mx + col * (cw + gap);
        int cy = y + row * (ch + 10);
        gdi_elevated_card(hdc, cx, cy, cw, ch, 12, pal->card_bg, pal->card_border, 1);
        gdi_round_rect(hdc, cx + 14, cy + 1, cw - 28, 3, 2, acc[i], acc[i], 0);
        gdi_draw_rect_w(hdc, cx + 14, cy + 12, cw - 28, 16, labels[i], g_fnt_small, pal->muted, DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS);
        gdi_draw_rect_w(hdc, cx + 14, cy + 32, cw - 28, 22, vals[i], g_fnt_h2, pal->text, DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS);
    }
}

static void paint_studio_transport_strip(VgaCtx hdc, int x, int y, int w, const ThemePal *pal, int li) {
    int can_play = (g_play_n > 0);
    double tot_s = vga_play_total_dur_s();
    double pos_s = can_play ? vga_get_play_pos_s() : 0.0;
    double frac = (tot_s > 0.01) ? vga_clamp(pos_s / tot_s, 0.0, 1.0) : 0.0;

    gdi_round_rect(hdc, x, y, w, 32, 10, pal->chart_bg, pal->card_border, 1);

    /* Play / Pause Pill Button */
    const char *p_lbl = vga_desk_str(li, g_playing ? DS_PAUSE_BTN : DS_PLAY_BTN);
    int pb_w = gdi_measure_text_w(hdc, p_lbl, g_fnt_bold) + 34;
    if (pb_w < 78) pb_w = 78;
    if (pb_w > 118) pb_w = 118;
    draw_btn(hdc, x + 4, y + 3, pb_w, 26, 8, p_lbl, g_playing ? 7 : 6,
             g_playing ? pal->coral : (can_play ? pal->primary_bg : pal->sec_bg),
             g_playing ? pal->coral : pal->primary_hov,
             pal->card_border, 0,
             can_play ? rgb(255, 255, 255) : pal->muted,
             g_fnt_bold, ACT_PLAY_TOGGLE, 0, 0, can_play);

    /* Right-side Boost Toggle Pill */
    const char *bst_s = vga_desk_str(li, g_auto_boost ? DS_BOOST_ON : DS_BOOST_OFF);
    int bst_w = gdi_measure_text_w(hdc, bst_s, g_fnt_small) + 20;
    if (bst_w < 84) bst_w = 84;
    if (bst_w > 132) bst_w = 132;
    int bst_x = x + w - bst_w - 4;
    draw_btn(hdc, bst_x, y + 4, bst_w, 24, 16, bst_s, 0,
             g_auto_boost ? pal->green_bg : pal->sec_bg, pal->sec_hov,
             g_auto_boost ? pal->green : pal->card_border, 1,
             g_auto_boost ? pal->green : pal->muted, g_fnt_small, ACT_SET_BOOST, 0, 0, 1);

    /* Time Readout */
    char t_cur[24], t_tot[24], t_lbl[56];
    fmt_mm_ss_tenths(pos_s, t_cur, sizeof(t_cur));
    fmt_mm_ss_tenths(tot_s, t_tot, sizeof(t_tot));
    snprintf(t_lbl, sizeof(t_lbl), "%s / %s", t_cur, t_tot);
    int tw = gdi_measure_text_w(hdc, t_lbl, g_fnt_small) + 14;
    if (tw < 92) tw = 92;
    int tx = bst_x - tw - 6;
    gdi_draw_rect_w(hdc, tx, y, tw, 32, t_lbl, g_fnt_small, g_playing ? pal->mint : pal->muted, DT_CENTER | DT_VCENTER | DT_SINGLELINE);

    /* Interactive Mini Waveform Scrubber */
    int sb_x = x + pb_w + 14;
    int sb_w = tx - sb_x - 8;
    if (sb_w >= 60) {
        g_seekbar_x = sb_x;
        g_seekbar_w = sb_w;
        if (can_play) add_hit(sb_x, y + 2, sb_w, 28, ACT_SEEK_TRANSPORT, 0, 0);

        int n_bars = sb_w / 5;
        if (n_bars < 16) n_bars = 16;
        if (n_bars > 120) n_bars = 120;
        double max_rms = 0.05;
        for (int i = 0; i < g_res.n_pitch_curve; ++i) {
            if (g_res.pitch_curve[i].rms > max_rms) max_rms = g_res.pitch_curve[i].rms;
        }
        int mid_y = y + 16;
        for (int b = 0; b < n_bars; ++b) {
            double u0 = (double)b / (double)n_bars;
            double u1 = (double)(b + 1) / (double)n_bars;
            int bx = sb_x + (int)(u0 * (double)sb_w) + 1;
            int bw_b = (int)((u1 - u0) * (double)sb_w) - 2;
            if (bw_b < 2) bw_b = 2;

            double r_val = 0.14;
            double f_val = -1.0;
            if (g_res.n_pitch_curve > 0) {
                int idx0 = (int)(u0 * (double)g_res.n_pitch_curve);
                int idx1 = (int)(u1 * (double)g_res.n_pitch_curve);
                if (idx1 <= idx0) idx1 = idx0 + 1;
                if (idx1 > g_res.n_pitch_curve) idx1 = g_res.n_pitch_curve;
                double rmax = 0.0, fsum = 0.0;
                int fcnt = 0;
                for (int k = idx0; k < idx1; ++k) {
                    if (g_res.pitch_curve[k].rms > rmax) rmax = g_res.pitch_curve[k].rms;
                    if (g_res.pitch_curve[k].f0 > 60.0) { fsum += g_res.pitch_curve[k].f0; fcnt++; }
                }
                r_val = rmax / max_rms;
                if (fcnt > 0) f_val = fsum / (double)fcnt;
            }
            int bh = 3 + (int)(vga_clamp(r_val, 0.0, 1.0) * 17.0);
            int played = (u0 <= frac && (g_playing || pos_s > 0.015));
            uint32_t act_c = (f_val >= 170.0) ? pal->female : ((f_val > 0.0 && f_val <= 150.0) ? pal->male : (f_val > 0.0 ? pal->overlap : pal->mint));
            uint32_t idle_c = blend_rgb(pal->chart_bg, f_val > 0.0 ? act_c : pal->muted, 0.36);
            uint32_t col = played ? act_c : idle_c;
            gdi_round_rect(hdc, bx, mid_y - bh / 2, bw_b, bh, 2, col, col, 0);
        }
        if (can_play && (g_playing || pos_s > 0.015)) {
            int sx = sb_x + (int)(frac * (double)sb_w);
            gdi_round_rect(hdc, sx - 2, y + 4, 4, 24, 2, pal->needle, pal->mint, 1);
        }
    }
}

static void paint_result_views(VgaCtx hdc, int W, int H, const ThemePal *pal, int li) {
    ensure_scratch();
    gdi_ambient_aurora(W, H, pal);
    int mw = (W - 36 > 1220) ? 1220 : (W - 36);
    int mx = (W - mw) / 2;
    int vy = g_header_h + 12;

    /* 1. Persistent Pinned Studio Verdict + Audio Transport Card (Dual Pink & Blue Radiance in Dark & Light) */
    int vcard_h = 186;
    gdi_radiance_card(hdc, mx, vy, mw, vcard_h, 16, pal->card_bg, pal->card_border, 1, pal, 1.25);
    gdi_draw_f2m_gradient_bar(hdc, mx + 14, vy + 1, mw - 28, 3, 2, pal);

    char fp_s[24], mp_s[24];
    snprintf(fp_s, sizeof(fp_s), "%.1f%%", g_res.female_pct);
    snprintf(mp_s, sizeof(mp_s), "%.1f%%", g_res.male_pct);
    int vside_w = (mw < 780) ? 146 : 196;
    gdi_text_w(hdc, mx + 22, vy + 15, fp_s, g_fnt_hero, pal->female);
    gdi_draw_rect_w(hdc, mx + 22, vy + 57, vside_w, 18, vga_ui(li, U_FEMALE_LIKELIHOOD), g_fnt_small, pal->muted, DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS);

    gdi_draw_rect_w(hdc, mx + mw - 22 - vside_w, vy + 15, vside_w, 40, mp_s, g_fnt_hero, pal->male, DT_RIGHT | DT_SINGLELINE);
    gdi_draw_rect_w(hdc, mx + mw - 22 - vside_w, vy + 57, vside_w, 18, vga_ui(li, U_MALE_LIKELIHOOD), g_fnt_small, pal->muted, DT_RIGHT | DT_SINGLELINE | DT_END_ELLIPSIS);

    /* Center Verdict Pill + Confidence + Clean Acoustic Summary Line */
    const char *verd = vga_tr_verdict(g_res.scores.verdict_code, g_lang);
    const char *conf = vga_tr_conf(g_res.scores.conf_code, g_lang);
    uint32_t vc = (g_res.female_pct >= 60.0) ? pal->female : ((g_res.male_pct >= 60.0) ? pal->male : pal->overlap);
    uint32_t vbg = (g_res.female_pct >= 60.0) ? pal->female_bg : ((g_res.male_pct >= 60.0) ? pal->male_bg : pal->overlap_bg);
    char clbl[80]; snprintf(clbl, sizeof(clbl), "·  %s", conf);
    int c_x0 = mx + 22 + vside_w + 8;
    int c_x1 = mx + mw - 22 - vside_w - 8;
    int c_avail = c_x1 - c_x0;
    int pill_w = gdi_measure_text_w(hdc, verd, g_fnt_small) + 30;
    if (pill_w < 120) pill_w = 120;
    if (pill_w > c_avail) pill_w = c_avail;
    int conf_w = gdi_measure_text_w(hdc, clbl, g_fnt_body);
    int tot_cw = pill_w + ((c_avail - pill_w >= 54) ? (10 + conf_w) : 0);
    if (tot_cw > c_avail) tot_cw = c_avail;
    int pill_x = c_x0 + (c_avail - tot_cw) / 2;
    gdi_round_rect(hdc, pill_x, vy + 18, pill_w, 26, 24, vbg, vc, 1);
    gdi_draw_rect_w(hdc, pill_x + 6, vy + 18, pill_w - 12, 26, verd, g_fnt_small, vc, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    int conf_rem = c_x1 - (pill_x + pill_w + 10);
    if (conf_rem >= 44) {
        gdi_draw_rect_w(hdc, pill_x + pill_w + 10, vy + 21, conf_rem, 20, clbl, g_fnt_body, pal->muted, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    }

    char note[16], vtl_part[32], meta[256];
    vga_hz_to_note(g_res.f0_median, note, sizeof(note));
    if (g_res.vtl_cm > 0.0) snprintf(vtl_part, sizeof(vtl_part), "VTL %.1f cm  ·  ", g_res.vtl_cm);
    else vtl_part[0] = '\0';
    snprintf(meta, sizeof(meta), "%.32s  ·  F0 %.0f Hz (%s)  ·  %s%s %.1fs  ·  SNR %.0f dB",
             g_res.filename, g_res.f0_median, note, vtl_part,
             vga_ui(li, U_VOICED_WORD), g_res.voiced_duration_s, g_res.snr_db);
    gdi_draw_rect_w(hdc, c_x0, vy + 51, (c_avail > 140) ? c_avail : (mw - 44), 20, meta, g_fnt_small, pal->muted, DT_CENTER | DT_SINGLELINE | DT_END_ELLIPSIS);

    /* Horizontal Spectrum Slider Bar + Active Goal Zone Highlight */
    int bar_x = mx + 24, bar_w = mw - 48, bar_y = vy + 84, bar_h = 15;
    gdi_draw_f2m_gradient_bar(hdc, bar_x, bar_y, bar_w, bar_h, 8, pal);
    gdi_line(hdc, bar_x + bar_w / 2, bar_y - 2, bar_x + bar_w / 2, bar_y + bar_h + 2, pal->muted, 1);

    double anim_f = 50.0 + (g_res.female_pct - 50.0) * g_anim_result_t;
    int nx = bar_x + (int)(vga_clamp((100.0 - anim_f) / 100.0, 0.005, 0.995) * bar_w);
    uint32_t thumb_acc = (anim_f >= 58.0) ? pal->female : ((anim_f <= 42.0) ? pal->male : pal->iris_glow);
    gdi_radial_glow(nx, bar_y + bar_h / 2, 22, thumb_acc, 0.28);
    gdi_round_rect(hdc, nx - 6, bar_y - 5, 12, bar_h + 10, 6, pal->card_bg, thumb_acc, 2);
    gdi_round_rect(hdc, nx - 2, bar_y - 1, 4, bar_h + 2, 2, pal->needle, pal->needle, 0);

    gdi_draw_rect_w(hdc, bar_x, bar_y + 20, bar_w / 3, 16, vga_ui(li, U_GAUGE_L), g_fnt_small, pal->female, DT_LEFT | DT_SINGLELINE);
    gdi_draw_rect_w(hdc, bar_x + bar_w / 3, bar_y + 20, bar_w / 3, 16, vga_ui(li, U_GAUGE_M), g_fnt_small, pal->muted, DT_CENTER | DT_SINGLELINE);
    gdi_draw_rect_w(hdc, bar_x + (2 * bar_w) / 3, bar_y + 20, bar_w / 3, 16, vga_ui(li, U_GAUGE_R), g_fnt_small, pal->male, DT_RIGHT | DT_SINGLELINE);

    /* Integrated Studio Audio Transport & Pitch-Colored Scrubber Strip */
    paint_studio_transport_strip(hdc, mx + 20, vy + 144, mw - 40, pal, li);

    /* Clip scrollable tab body cleanly underneath the pinned Verdict Card */
    int tab_top = vy + vcard_h + 10;
    int sv_tab = vga_clip_push(hdc, 1, tab_top, W - 1, H - 1);
    g_hit_clip_on = 1; g_hit_clip_y0 = tab_top; g_hit_clip_y1 = H - 1;
    int y = tab_top + 2 - (int)g_scroll_y;

    /* 2. Active Tab Content */
    if (g_tab == TAB_OVERVIEW) {
        /* Compact recording quality warning banner when triggered */
        char warn_line[256] = "";
        int wn = 0;
        if (g_res.clipped_pct > 0.5) wn += snprintf(warn_line + wn, sizeof(warn_line) - wn, "%s", vga_desk_str(li, DS_WARN_CLIP));
        if (g_res.snr_db < 10.0)     wn += snprintf(warn_line + wn, sizeof(warn_line) - wn, "%s%s", wn ? "  ·  " : "", vga_desk_str(li, DS_WARN_SNR));
        if (g_res.voiced_duration_s < 1.5) wn += snprintf(warn_line + wn, sizeof(warn_line) - wn, "%s%s", wn ? "  ·  " : "", vga_desk_str(li, DS_WARN_SHORT));
        if (g_res.effective_bandwidth_hz > 0 && g_res.effective_bandwidth_hz < 7500) {
            snprintf(warn_line + wn, sizeof(warn_line) - wn, "%s%s", wn ? "  ·  " : "", vga_desk_str(li, DS_WARN_BW));
        }
        if (warn_line[0]) {
            int wh = gdi_measure_wrapped_h(hdc, warn_line, mw - 48, g_fnt_small);
            int wcard_h = (wh + 18 > 34) ? (wh + 18) : 34;
            gdi_round_rect(hdc, mx, y, mw, wcard_h, 10, pal->overlap_bg, pal->overlap, 1);
            gdi_draw_rect_w(hdc, mx + 16, y + 6, mw - 32, wcard_h - 12, warn_line, g_fnt_small, pal->overlap, DT_LEFT | DT_VCENTER | DT_WORDBREAK);
            y += wcard_h + 10;
        }

        int top_y = y;
        int stacked = (mw < 740);
        int rw = stacked ? mw : ((mw >= 780) ? 336 : 310);
        int lw = stacked ? mw : (mw - rw - 12);

        if (!stacked) draw_overview_radar(hdc, mx + mw - rw, top_y, rw, 238, pal, li);

        const char *mode_raw = (strcmp(g_expl, "combined") == 0)
            ? vga_ui(li, U_EXPL_COMB)
            : ((strcmp(g_expl, "expert") == 0) ? vga_ui(li, U_EXPL_EXP) : vga_ui(li, U_EXPL_BEG));
        char mode_lbl[64];
        snprintf(mode_lbl, sizeof(mode_lbl), "%s  ⟳", mode_raw);
        int mode_w = gdi_measure_text_w(hdc, mode_lbl, g_fnt_small) + 26;
        if (mode_w < 96) mode_w = 96;
        if (mode_w > 164) mode_w = 164;

        int ly = top_y;
        int is_exp = (strcmp(g_expl, "expert") == 0);
        if (!is_exp) {
            vga_build_beginner_summary(&g_res, g_lang, g_sc->summary, sizeof(g_sc->summary));
            int sh = gdi_measure_wrapped_h(hdc, g_sc->summary, lw - 36, g_fnt_body);
            int sum_h = sh + 52;
            if (sum_h < 156) sum_h = 156;
            gdi_elevated_card(hdc, mx, ly, lw, sum_h, 14, pal->sum_bg, pal->sum_border, 1);
            static const int exp_keys[3] = {U_EXPL_BEG, U_EXPL_COMB, U_EXPL_EXP};
            static const char *const exp_ids[3] = {"beginner", "combined", "expert"};
            static const int exp_prms[3] = {1, 0, 2};
            int seg_tot = 0, seg_w[3];
            for (int m = 0; m < 3; ++m) {
                seg_w[m] = gdi_measure_text_w(hdc, vga_ui(li, exp_keys[m]), g_fnt_small) + 18;
                if (seg_w[m] < 66) seg_w[m] = 66;
                seg_tot += seg_w[m] + ((m < 2) ? 4 : 0);
            }
            if (lw - seg_tot >= 180) {
                gdi_draw_rect_w(hdc, mx + 18, ly + 13, lw - seg_tot - 36, 22, vga_ui(li, U_SUMMARY_TITLE), g_fnt_title, pal->text, DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS);
                int sx = mx + lw - seg_tot - 14;
                for (int m = 0; m < 3; ++m) {
                    int msel = (strcmp(g_expl, exp_ids[m]) == 0);
                    draw_btn(hdc, sx, ly + 10, seg_w[m], 24, 14, vga_ui(li, exp_keys[m]), 0,
                             msel ? pal->primary_bg : pal->sec_bg, msel ? pal->primary_hov : pal->sec_hov,
                             msel ? pal->primary_bg : pal->card_border, msel ? 0 : 1,
                             msel ? rgb(255, 255, 255) : pal->muted, g_fnt_small, ACT_SET_EXPL, exp_prms[m], 0, 1);
                    sx += seg_w[m] + 4;
                }
            } else {
                gdi_draw_rect_w(hdc, mx + 18, ly + 13, lw - mode_w - 42, 22, vga_ui(li, U_SUMMARY_TITLE), g_fnt_title, pal->text, DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS);
                draw_btn(hdc, mx + lw - mode_w - 14, ly + 10, mode_w, 24, 24, mode_lbl, 0,
                         pal->sec_bg, pal->sec_hov, pal->mint, 1, pal->mint, g_fnt_small, ACT_CYCLE_EXPL, 0, 0, 1);
            }
            gdi_draw_rect_w(hdc, mx + 18, ly + 40, lw - 36, sh + 6, g_sc->summary, g_fnt_body, pal->text, DT_LEFT | DT_WORDBREAK);
            ly += sum_h + 10;
        }

        /* Coaching Callout Banner on left column */
        const char *cb_txt = vga_ui(li, U_COACH_CALLOUT);
        char cb_btn_buf[96];
        if (strcmp(g_identity, "female") == 0) snprintf(cb_btn_buf, sizeof(cb_btn_buf), "%s (%s)", vga_ui(li, U_OPEN_COACHING), vga_desk_str(li, DS_ONB_FEMALE));
        else if (strcmp(g_identity, "male") == 0) snprintf(cb_btn_buf, sizeof(cb_btn_buf), "%s (%s)", vga_ui(li, U_OPEN_COACHING), vga_desk_str(li, DS_ONB_MALE));
        else if (strcmp(g_identity, "nonbinary") == 0) snprintf(cb_btn_buf, sizeof(cb_btn_buf), "%s (%s)", vga_ui(li, U_OPEN_COACHING), vga_desk_str(li, DS_ONB_NB));
        else snprintf(cb_btn_buf, sizeof(cb_btn_buf), "%s", vga_ui(li, U_OPEN_COACHING));
        const char *cb_btn = cb_btn_buf;
        int cb_bw = gdi_measure_text_w(hdc, cb_btn, g_fnt_bold) + 30;
        if (cb_bw < 174) cb_bw = 174;
        if (cb_bw > 290) cb_bw = 290;
        int extra_mw = is_exp ? (mode_w + 10) : 0;
        int avail_cb_tw = lw - cb_bw - extra_mw - 42;
        if (avail_cb_tw < 200) {
            int cb_th = gdi_measure_wrapped_h(hdc, cb_txt, lw - 36, g_fnt_bold);
            int cb_h = 14 + cb_th + 10 + 36 + 14;
            gdi_elevated_card(hdc, mx, ly, lw, cb_h, 14, pal->sum_bg, pal->card_border, 1);
            gdi_draw_rect_w(hdc, mx + 18, ly + 12, lw - 36, cb_th + 4, cb_txt, g_fnt_bold, pal->text, DT_LEFT | DT_WORDBREAK);
            int row_by = ly + 12 + cb_th + 10;
            if (is_exp) {
                draw_btn(hdc, mx + 18, row_by + 4, mode_w, 28, 28,
                         mode_lbl, 0, pal->sec_bg, pal->sec_hov, pal->mint, 1, pal->mint, g_fnt_small, ACT_CYCLE_EXPL, 0, 0, 1);
            }
            draw_btn(hdc, mx + lw - cb_bw - 14, row_by, cb_bw, 36, 36,
                     cb_btn, 0,
                     pal->primary_bg, pal->primary_hov, pal->primary_bg, 0, rgb(255, 255, 255),
                     g_fnt_bold, ACT_TAB_SELECT, TAB_COACHING, 0, 1);
            ly += cb_h;
        } else {
            int cb_th = gdi_measure_wrapped_h(hdc, cb_txt, avail_cb_tw, g_fnt_bold);
            int cb_h = (cb_th + 24 > 62) ? (cb_th + 24) : 62;
            gdi_elevated_card(hdc, mx, ly, lw, cb_h, 14, pal->sum_bg, pal->card_border, 1);
            gdi_draw_rect_w(hdc, mx + 18, ly + 10, avail_cb_tw, cb_h - 20, cb_txt, g_fnt_bold, pal->text, DT_LEFT | DT_VCENTER | DT_WORDBREAK);
            if (is_exp) {
                draw_btn(hdc, mx + lw - cb_bw - mode_w - 24, ly + (cb_h - 28) / 2, mode_w, 28, 28,
                         mode_lbl, 0, pal->sec_bg, pal->sec_hov, pal->mint, 1, pal->mint, g_fnt_small, ACT_CYCLE_EXPL, 0, 0, 1);
            }
            draw_btn(hdc, mx + lw - cb_bw - 14, ly + (cb_h - 36) / 2, cb_bw, 36, 36,
                     cb_btn, 0,
                     pal->primary_bg, pal->primary_hov, pal->primary_bg, 0, rgb(255, 255, 255),
                     g_fnt_bold, ACT_TAB_SELECT, TAB_COACHING, 0, 1);
            ly += cb_h;
        }

        if (stacked) {
            ly += 12;
            draw_overview_radar(hdc, mx, ly, mw, 244, pal, li);
            y = ly + 256;
        } else {
            y = (ly > top_y + 238) ? (ly + 12) : (top_y + 238 + 12);
        }

        /* 5 Clickable Acoustic Pillar Cards + Observations (2-col on wide desktop, 1-col on narrow) */
        int prof = get_effective_profile_mode();
        int beg_only = (strcmp(g_expl, "beginner") == 0);
        char obs_txt[768];
        build_observations_text(li, obs_txt, sizeof(obs_txt));

        if (mw >= 920) {
            int col_gap = 12;
            int cw = (mw - col_gap) / 2;
            for (int r_idx = 0; r_idx < 3; ++r_idx) {
                int i0 = r_idx * 2;
                int h0 = measure_pillar_card_h(hdc, i0, cw, pal, li, beg_only);
                int h1 = (i0 + 1 < 5)
                    ? measure_pillar_card_h(hdc, i0 + 1, cw, pal, li, beg_only)
                    : (48 + gdi_measure_wrapped_h(hdc, obs_txt, cw - 36, g_fnt_body) + 12);
                int row_h = (h0 > h1) ? h0 : h1;
                if (row_h < 126) row_h = 126;

                draw_pillar_card(hdc, i0, mx, y, cw, row_h, pal, li, prof, beg_only);
                if (i0 + 1 < 5) {
                    draw_pillar_card(hdc, i0 + 1, mx + cw + col_gap, y, cw, row_h, pal, li, prof, beg_only);
                } else {
                    int ox = mx + cw + col_gap;
                    gdi_elevated_card(hdc, ox, y, cw, row_h, 14, pal->card_bg, pal->card_border, 1);
                    gdi_text_w(hdc, ox + 18, y + 14, vga_ui(li, U_OBS_TITLE), g_fnt_title, pal->text);
                    gdi_draw_rect_w(hdc, ox + 18, y + 42, cw - 36, row_h - 52, obs_txt, g_fnt_body, pal->muted, DT_LEFT | DT_WORDBREAK);
                }
                y += row_h + 12;
            }
        } else {
            for (int i = 0; i < 5; ++i) {
                int ch = measure_pillar_card_h(hdc, i, mw, pal, li, beg_only);
                draw_pillar_card(hdc, i, mx, y, mw, ch, pal, li, prof, beg_only);
                y += ch + 10;
            }
            int oh = gdi_measure_wrapped_h(hdc, obs_txt, mw - 36, g_fnt_body);
            int och = 46 + oh + 14; if (och < 74) och = 74;
            gdi_elevated_card(hdc, mx, y, mw, och, 14, pal->card_bg, pal->card_border, 1);
            gdi_text_w(hdc, mx + 18, y + 14, vga_ui(li, U_OBS_TITLE), g_fnt_title, pal->text);
            gdi_draw_rect_w(hdc, mx + 18, y + 40, mw - 36, och - 48, obs_txt, g_fnt_body, pal->muted, DT_LEFT | DT_WORDBREAK);
            y += och + 14;
        }
    } else if (g_tab == TAB_COACHING) {
        /* Strictly Identity-Gated Privacy Banner */
        int id_f = (strcmp(g_identity, "female") == 0);
        int id_m = (strcmp(g_identity, "male") == 0);
        int id_nb = (strcmp(g_identity, "nonbinary") == 0);
        int any_id = (id_f || id_m || id_nb);

        const char *lbl_f  = vga_ui(li, U_ID_F);
        const char *lbl_m  = vga_ui(li, U_ID_M);
        const char *lbl_nb = vga_ui(li, U_ID_NB);
        const char *lbl_rs = vga_ui(li, U_HIDE_TIPS);
        int w_f   = gdi_measure_text_w(hdc, lbl_f,  g_fnt_bold) + 32; if (w_f < 210) w_f = 210;
        int w_m   = gdi_measure_text_w(hdc, lbl_m,  g_fnt_bold) + 32; if (w_m < 200) w_m = 200;
        int w_nb  = gdi_measure_text_w(hdc, lbl_nb, g_fnt_bold) + 32; if (w_nb < 200) w_nb = 200;
        int w_rst = gdi_measure_text_w(hdc, lbl_rs, g_fnt_bold) + 28; if (w_rst < 140) w_rst = 140;

        int bx = mx + 20, max_r = mx + mw - 20;
        int rows_used = 1;
        if (bx + w_f > max_r) { rows_used++; bx = mx + 20; } else { bx += w_f + 10; }
        if (bx + w_m > max_r) { rows_used++; bx = mx + 20 + w_m + 10; } else { bx += w_m + 10; }
        if (bx + w_nb > max_r) { rows_used++; bx = mx + 20 + w_nb + 10; } else { bx += w_nb + 10; }
        if (any_id && bx + w_rst > max_r) rows_used++;

        int banner_h = 74 + rows_used * 42;
        gdi_radiance_card(hdc, mx, y, mw, banner_h, 14, pal->card_bg, pal->card_border, 1, pal, 0.85);
        gdi_text_w(hdc, mx + 20, y + 14, vga_ui(li, U_COACH_TITLE), g_fnt_h2, pal->text);
        gdi_draw_rect_w(hdc, mx + 20, y + 40, mw - 40, 22, vga_ui(li, U_COACH_DESC), g_fnt_body, pal->muted, DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS);

        int dark = (strcmp(g_theme, "dark") == 0);
        uint32_t nb_fill = dark ? rgb(139, 92, 246) : rgb(124, 58, 237);
        uint32_t nb_hov  = dark ? rgb(124, 58, 237) : rgb(109, 40, 217);

        bx = mx + 20;
        int by = y + 68;
        uint32_t f_hov  = id_f  ? blend_rgb(pal->female, rgb(255, 255, 255), 0.14) : pal->sec_hov;
        uint32_t nb_h_u = id_nb ? nb_hov : pal->sec_hov;
        draw_btn(hdc, bx, by, w_f, 34, 34, lbl_f, 0,
                 id_f ? pal->female : pal->sec_bg, f_hov, pal->female, id_f ? 0 : 1,
                 id_f ? rgb(255, 255, 255) : pal->text, g_fnt_bold, ACT_ID_SELECT, 1, 0, 1);
        bx += w_f + 10;
        if (bx + w_m > max_r) { bx = mx + 20; by += 42; }
        draw_btn(hdc, bx, by, w_m, 34, 34, lbl_m, 0,
                 id_m ? pal->primary_bg : pal->sec_bg, id_m ? pal->primary_hov : pal->sec_hov, pal->primary_bg, id_m ? 0 : 1,
                 id_m ? rgb(255, 255, 255) : pal->text, g_fnt_bold, ACT_ID_SELECT, 2, 0, 1);
        bx += w_m + 10;
        if (bx + w_nb > max_r) { bx = mx + 20; by += 42; }
        draw_btn(hdc, bx, by, w_nb, 34, 34, lbl_nb, 0,
                 id_nb ? nb_fill : pal->sec_bg, nb_h_u, nb_fill, id_nb ? 0 : 1,
                 id_nb ? rgb(255, 255, 255) : pal->text, g_fnt_bold, ACT_ID_SELECT, 3, 0, 1);
        bx += w_nb + 10;
        if (any_id) {
            if (bx + w_rst > max_r) { bx = mx + 20; by += 42; }
            draw_btn(hdc, bx, by, w_rst, 34, 34, lbl_rs, 0,
                     pal->sec_bg, pal->sec_hov, pal->card_border, 1, pal->muted, g_fnt_bold, ACT_ID_SELECT, 0, 0, 1);
        }
        y += banner_h + 12;

        if (!any_id) {
            gdi_round_rect(hdc, mx, y, mw, 130, 14, pal->card_bg, pal->card_border, 1);
            draw_adw_icon(hdc, 10, mx + mw / 2, y + 46, pal->muted, pal->card_bg);
            gdi_draw_rect_w(hdc, mx + 40, y + 74, mw - 80, 40,
                            vga_ui(li, U_LOCKED_MSG),
                            g_fnt_body, pal->muted, DT_CENTER | DT_WORDBREAK);
            y += 144;
        } else {
            const char *goal_hdr = id_f
                ? vga_ui(li, U_GOAL_F)
                : (id_m ? vga_ui(li, U_GOAL_M) : vga_ui(li, U_GOAL_NB));
            gdi_text_w(hdc, mx + 4, y + 2, goal_hdr, g_fnt_title, pal->text);
            y += 28;
            g_sc->n_coach = vga_build_coaching(&g_res, g_identity, g_lang, g_sc->coach, 6);
            for (int i = 0; i < g_sc->n_coach; ++i) {
                const VgaCoachItem *it = &g_sc->coach[i];
                int h1 = gdi_measure_wrapped_h(hdc, it->what_to_do, mw - 44, g_fnt_body);
                int h2 = gdi_measure_wrapped_h(hdc, it->exercise_steps, mw - 64, g_fnt_body);
                int ch = 132 + h1 + h2;
                gdi_elevated_card(hdc, mx, y, mw, ch, 14, pal->card_bg, pal->card_border, 1);

                uint32_t pc = (strcmp(it->priority, "high") == 0) ? pal->coral : ((strcmp(it->priority, "strength") == 0) ? pal->green : pal->overlap);
                uint32_t pbg = (strcmp(it->priority, "high") == 0) ? pal->coral_bg : ((strcmp(it->priority, "strength") == 0) ? pal->green_bg : pal->overlap_bg);
                gdi_round_rect(hdc, mx + 6, y + 14, 4, ch - 28, 4, pc, pc, 0);

                const char *pl = (strcmp(it->priority, "high") == 0) ? vga_ui(li, U_PRIO_HIGH)
                                 : ((strcmp(it->priority, "strength") == 0) ? vga_ui(li, U_PRIO_STR) : vga_ui(li, U_PRIO_MED));
                int pb_w = gdi_measure_text_w(hdc, pl, g_fnt_small) + 22;
                if (pb_w < 104) pb_w = 104;
                if (pb_w > 180) pb_w = 180;
                gdi_round_rect(hdc, mx + 20, y + 14, pb_w, 22, 18, pbg, pc, 1);
                gdi_draw_rect_w(hdc, mx + 20, y + 14, pb_w, 22, pl, g_fnt_small, pc, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
                gdi_draw_rect_w(hdc, mx + 30 + pb_w, y + 15, mw - 48 - pb_w, 22, it->title, g_fnt_title, pal->text, DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS);

                const char *arrow = strstr(it->current_vs_target, "  ->  ");
                if (arrow) {
                    char cur_b[160], tgt_b[160];
                    size_t clen = (size_t)(arrow - it->current_vs_target);
                    if (clen >= sizeof(cur_b)) clen = sizeof(cur_b) - 1;
                    memcpy(cur_b, it->current_vs_target, clen);
                    cur_b[clen] = '\0';
                    snprintf(tgt_b, sizeof(tgt_b), "%s", arrow + 6);
                    int cw_p = gdi_measure_text_w(hdc, cur_b, g_fnt_small) + 20;
                    int tw_p = gdi_measure_text_w(hdc, tgt_b, g_fnt_small) + 20;
                    int max_pw = (mw - 70) / 2;
                    if (cw_p > max_pw) cw_p = max_pw;
                    if (tw_p > max_pw) tw_p = max_pw;
                    gdi_round_rect(hdc, mx + 20, y + 42, cw_p, 22, 14, pal->sec_bg, pal->card_border, 1);
                    gdi_draw_rect_w(hdc, mx + 26, y + 42, cw_p - 12, 22, cur_b, g_fnt_small, pal->text, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
                    gdi_draw_rect_w(hdc, mx + 24 + cw_p, y + 42, 20, 22, "→", g_fnt_bold, pal->mint, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
                    gdi_round_rect(hdc, mx + 46 + cw_p, y + 42, tw_p, 22, 14, pal->green_bg, pal->mint, 1);
                    gdi_draw_rect_w(hdc, mx + 52 + cw_p, y + 42, tw_p - 12, 22, tgt_b, g_fnt_small, pal->mint, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
                } else {
                    int sw_p = gdi_measure_text_w(hdc, it->current_vs_target, g_fnt_small) + 22;
                    if (sw_p > mw - 40) sw_p = mw - 40;
                    gdi_round_rect(hdc, mx + 20, y + 42, sw_p, 22, 14, pal->green_bg, pal->green, 1);
                    gdi_draw_rect_w(hdc, mx + 26, y + 42, sw_p - 12, 22, it->current_vs_target, g_fnt_small, pal->green, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
                }
                gdi_draw_rect_w(hdc, mx + 20, y + 70, mw - 40, h1 + 4, it->what_to_do, g_fnt_body, pal->text, DT_LEFT | DT_WORDBREAK);

                int exy = y + 78 + h1;
                gdi_round_rect(hdc, mx + 20, exy, mw - 40, h2 + 42, 10, pal->sum_bg, pal->sum_border, 1);
                const char *dlbl = vga_ui(li, U_DRILL_LBL);
                char exhdr[200];
                if (!it->exercise_title[0] || strcmp(it->exercise_title, dlbl) == 0) {
                    snprintf(exhdr, sizeof(exhdr), "%s", dlbl);
                } else {
                    snprintf(exhdr, sizeof(exhdr), "%s: %s", dlbl, it->exercise_title);
                }
                const char *plive_s = vga_ui(li, U_PRACTICE_LIVE);
                int pl_w = gdi_measure_text_w(hdc, plive_s, g_fnt_small) + 26;
                if (pl_w < 150) pl_w = 150;
                if (pl_w > 220) pl_w = 220;
                gdi_draw_rect_w(hdc, mx + 30, exy + 10, mw - 68 - pl_w, 20, exhdr, g_fnt_bold, pal->text, DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS);
                draw_btn(hdc, mx + mw - 30 - pl_w, exy + 6, pl_w, 28, 28, plive_s, 0,
                         pal->primary_bg, pal->primary_hov, pal->primary_bg, 0, rgb(255, 255, 255), g_fnt_small, ACT_PRACTICE_LIVE, i, 0, 1);
                gdi_draw_rect_w(hdc, mx + 30, exy + 34, mw - 60, h2 + 4, it->exercise_steps, g_fnt_body, pal->muted, DT_LEFT | DT_WORDBREAK);
                y += ch + 10;
            }
        }
    } else if (g_tab == TAB_PITCH) {
        char k1[40], k2[40], k3[40], k4[40], n1[16];
        vga_hz_to_note(g_res.f0_median, n1, sizeof(n1));
        snprintf(k1, sizeof(k1), "%.1f Hz (%s)", g_res.f0_median, n1);
        snprintf(k2, sizeof(k2), "±%.1f Hz (%.2f st)", g_res.f0_std_hz, g_res.f0_std_st);
        snprintf(k3, sizeof(k3), "%.0f – %.0f Hz", g_res.f0_p10, g_res.f0_p90);
        snprintf(k4, sizeof(k4), "%.2f%% / %.1f%%", g_res.jitter_local_pct, g_res.vocal_fry_pct);
        const char *lbls[4] = {vga_ui(li, U_AX_PITCH), VGA_DET_KEYS[6][li], "P10–P90", "Jitter / Fry"};
        const char *vals[4] = {k1, k2, k3, k4};
        paint_kpi_strip(hdc, mx, mw, y, pal, lbls, vals);
        y += (mw >= 700) ? 74 : 148;
        draw_pitch_timeline(hdc, mx, y, mw, 286, &g_res, pal, li);
        y += 298;
        draw_pitch_histogram(hdc, mx, y, mw, 250, &g_res, pal, li);
        y += 264;
    } else if (g_tab == TAB_FORMANTS) {
        const char *na_s = vga_ui(li, U_NA);
        char k1[40], k2[40], k3[40], k4[40], s1[16], s2[16], sh[16], ss[16];
        if (g_res.vtl_cm > 0.0) snprintf(k1, sizeof(k1), "%.2f cm", g_res.vtl_cm);
        else snprintf(k1, sizeof(k1), "%s", na_s);
        if (g_res.delta_f_hz > 0.0) snprintf(k2, sizeof(k2), "%.0f Hz", g_res.delta_f_hz);
        else snprintf(k2, sizeof(k2), "%s", na_s);
        fmt_hz_opt(g_res.f1_open_median, na_s, s1, sizeof(s1));
        fmt_hz_opt(g_res.f2_p75, na_s, s2, sizeof(s2));
        snprintf(k3, sizeof(k3), "%s / %s", s1, s2);
        if (g_res.has_h1_h2) snprintf(sh, sizeof(sh), "%+.1f dB", g_res.h1_h2_median_db);
        else snprintf(sh, sizeof(sh), "%s", na_s);
        fmt_hz_opt(g_res.sibilant_cog_hz, na_s, ss, sizeof(ss));
        snprintf(k4, sizeof(k4), "%s / %s", sh, ss);
        const char *lbls[4] = {vga_ui(li, U_AX_VTL), "ΔF (F1–F4)", "F1 / F2 P75", "H1–H2 / /s/"};
        const char *vals[4] = {k1, k2, k3, k4};
        paint_kpi_strip(hdc, mx, mw, y, pal, lbls, vals);
        y += (mw >= 700) ? 74 : 148;
        if (mw < 760) {
            draw_vowel_space(hdc, mx, y, mw, 360, &g_res, pal, li);
            y += 372;
            draw_vtl_ladder(hdc, mx, y, mw, 360, &g_res, pal, li);
            y += 376;
        } else {
            int half = (mw - 12) / 2;
            int y_unscrolled = y + (int)g_scroll_y;
            int ch = H - y_unscrolled - 20;
            if (ch < 380) ch = 380;
            if (ch > 460) ch = 460;
            draw_vowel_space(hdc, mx, y, half, ch, &g_res, pal, li);
            draw_vtl_ladder(hdc, mx + half + 12, y, half, ch, &g_res, pal, li);
            y += ch + 16;
        }
    } else if (g_tab == TAB_DETAILS) {
        y = paint_details_tab(hdc, mx, mw, y, H, pal, li);
    }

    g_hit_clip_on = 0;
    vga_clip_pop(hdc, sv_tab, 1, g_header_h, W - 1, H - 1);
    int end_y = y + (int)g_scroll_y;
    int view_h = H - 16;
    g_scroll_max = (end_y > view_h) ? (double)(end_y - view_h) : 0.0;
    if (g_scroll_y > g_scroll_max) g_scroll_y = g_scroll_max;
}

static double clamp_modal_scroll(int total_h, int body_h) {
    g_modal_scroll_max = (total_h > body_h) ? (double)(total_h - body_h) : 0.0;
    if (g_modal_scroll_y < 0.0) g_modal_scroll_y = 0.0;
    if (g_modal_scroll_y > g_modal_scroll_max) g_modal_scroll_y = g_modal_scroll_max;
    return g_modal_scroll_y;
}

static void draw_modal_scrollbar(VgaCtx hdc, int mx, int mw, int body_top, int body_h, const ThemePal *pal) {
    if (g_modal_scroll_max <= 1.0 || body_h <= 40) return;
    double ratio = (double)body_h / ((double)body_h + g_modal_scroll_max);
    int th = (int)((double)body_h * ratio);
    if (th < 28) th = 28;
    int ty = body_top + (int)((double)(body_h - th) * (g_modal_scroll_y / g_modal_scroll_max));
    gdi_round_rect(hdc, mx + mw - 10, ty, 4, th, 4, pal->grid, pal->grid, 0);
}

/* Preferences Modal (Adw.PreferencesDialog + 10-Language Grid + Interface Scale + Self-Explanatory Room Noise Filter) */
static void paint_settings_modal(VgaCtx hdc, int W, int H, const ThemePal *pal, int li) {
    int mw = (W - 40 < 640) ? (W - 40) : 640;
    int mh = (H - 36 < 768) ? (H - 36) : 768;
    if (mh < 300) mh = H - 16;
    int mx = (W - mw) / 2, my = (H - mh) / 2;
    if (my < 18) my = 18;
    int dark = (strcmp(g_theme, "dark") == 0);

    gdi_dim_backdrop(0, W, H, dark);
    add_hit(0, 0, W, H, ACT_CLOSE_SETTINGS, 0, 0);
    gdi_card_shadow(hdc, mx, my, mw, mh, 16, dark);
    gdi_round_rect(hdc, mx, my, mw, mh, 16, pal->win_bg, pal->card_border, 2);
    add_hit(mx, my, mw, mh, ACT_NONE, 0, 0);

    gdi_draw_rect_w(hdc, mx, my + 12, mw, 28, vga_ui(li, U_SET_TITLE), g_fnt_h2, pal->text, DT_CENTER | DT_SINGLELINE);
    int c_idx = add_hit(mx + mw - 42, my + 12, 28, 28, ACT_CLOSE_SETTINGS, 0, 0);
    int c_hov = (c_idx >= 0 && g_hover_idx == c_idx);
    double scx = (double)(mx + mw - 28), scy = (double)(my + 26);
    gdi_circle_f(scx, scy, 13.0, c_hov ? pal->coral : pal->sec_bg, pal->sec_bg, 0.0, 1.0);
    gdi_line_aa(scx - 4.0, scy - 4.0, scx + 4.0, scy + 4.0, c_hov ? rgb(255, 255, 255) : pal->text, 1.7, 1.0);
    gdi_line_aa(scx - 4.0, scy + 4.0, scx + 4.0, scy - 4.0, c_hov ? rgb(255, 255, 255) : pal->text, 1.7, 1.0);

    int body_top = my + 44, body_bot = my + mh - 10, body_h = body_bot - body_top;
    double ms = clamp_modal_scroll(730, body_h);
    int sv_set = vga_clip_push(hdc, mx + 2, body_top, mx + mw - 2, body_bot);
    g_hit_clip_on = 1; g_hit_clip_y0 = body_top; g_hit_clip_y1 = body_bot;

    int gx = mx + 22, gw = mw - 44;
    int cy = my + 46 - (int)ms;

    /* GROUP 1: Language (5x2 grid), Theme, Explanations, Scale & Voice Identity */
    gdi_text_w(hdc, gx + 4, cy, vga_ui(li, U_SET_GRP1), g_fnt_bold, pal->text);
    cy += 19;
    gdi_round_rect(hdc, gx, cy, gw, 244, 12, pal->card_bg, pal->card_border, 1);

    /* Row 1: 10 Languages in 5x2 grid */
    gdi_draw_rect_w(hdc, gx + 14, cy + 4, gw - 28, 22, vga_ui(li, U_SET_LANG), g_fnt_bold, pal->text, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    int lg_gap = 6;
    int cell_w = (gw - 28 - 4 * lg_gap) / 5;
    for (int i = 0; i < VGA_NUM_LANGS; ++i) {
        int col = i % 5, row = i / 5;
        int lx = gx + 14 + col * (cell_w + lg_gap);
        int ly = cy + 28 + row * 30;
        int sel = (strcmp(g_lang, VGA_LANG_CODES[i]) == 0);
        draw_btn(hdc, lx, ly, cell_w, 26, 6, VGA_LANG_NAMES[i], 0,
                 sel ? pal->primary_bg : pal->sec_bg, sel ? pal->primary_hov : pal->sec_hov, pal->card_border, 0,
                 sel ? rgb(255, 255, 255) : pal->text, g_fnt_small, ACT_SET_LANG, i, 0, 1);
    }
    gdi_line(hdc, gx + 1, cy + 92, gx + gw - 1, cy + 92, pal->card_border, 1);

    /* Row 2: Theme */
    int dark_sel = (strcmp(g_theme, "dark") == 0);
    int light_sel = (strcmp(g_theme, "light") == 0);
    gdi_draw_rect_w(hdc, gx + 14, cy + 97, gw - 230, 28, vga_ui(li, U_SET_THEME), g_fnt_bold, pal->text, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    draw_btn(hdc, gx + gw - 208, cy + 97, 94, 28, 7, vga_ui(li, U_SET_DARK), 0, dark_sel ? pal->primary_bg : pal->sec_bg, dark_sel ? pal->primary_hov : pal->sec_hov, pal->card_border, 0, dark_sel ? rgb(255, 255, 255) : pal->text, g_fnt_small, ACT_SET_THEME, 0, 0, 1);
    draw_btn(hdc, gx + gw - 108, cy + 97, 94, 28, 7, vga_ui(li, U_SET_LIGHT), 0, light_sel ? pal->primary_bg : pal->sec_bg, light_sel ? pal->primary_hov : pal->sec_hov, pal->card_border, 0, light_sel ? rgb(255, 255, 255) : pal->text, g_fnt_small, ACT_SET_THEME, 1, 0, 1);
    gdi_line(hdc, gx + 1, cy + 130, gx + gw - 1, cy + 130, pal->card_border, 1);

    /* Row 3: Explanation Style (Beginner first as default) */
    gdi_draw_rect_w(hdc, gx + 14, cy + 135, gw - 332, 28, vga_ui(li, U_SET_EXPL), g_fnt_bold, pal->text, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    static const int e_keys[3] = {U_EXPL_BEG, U_EXPL_COMB, U_EXPL_EXP};
    static const char *const e_id[3] = {"beginner", "combined", "expert"};
    static const int e_param[3] = {1, 0, 2};
    for (int i = 0; i < 3; ++i) {
        int sel = (strcmp(g_expl, e_id[i]) == 0);
        draw_btn(hdc, gx + gw - 314 + i * 102, cy + 135, 96, 28, 7, vga_ui(li, e_keys[i]), 0,
                 sel ? pal->primary_bg : pal->sec_bg, sel ? pal->primary_hov : pal->sec_hov, pal->card_border, 0,
                 sel ? rgb(255, 255, 255) : pal->text, g_fnt_small, ACT_SET_EXPL, e_param[i], 0, 1);
    }
    gdi_line(hdc, gx + 1, cy + 168, gx + gw - 1, cy + 168, pal->card_border, 1);

    /* Row 4: Interface Scale (100% - 175%) */
    gdi_draw_rect_w(hdc, gx + 14, cy + 173, gw - 322, 28, vga_ui(li, U_SET_SCALE), g_fnt_bold, pal->text, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    static const int scales[5] = {100, 115, 125, 150, 175};
    for (int i = 0; i < 5; ++i) {
        char sl[16]; snprintf(sl, sizeof(sl), "%d%%", scales[i]);
        int sel = (g_ui_scale_pct == scales[i]);
        draw_btn(hdc, gx + gw - 300 + i * 58, cy + 173, 54, 28, 7, sl, 0,
                 sel ? pal->primary_bg : pal->sec_bg, sel ? pal->primary_hov : pal->sec_hov, pal->card_border, 0,
                 sel ? rgb(255, 255, 255) : pal->text, g_fnt_small, ACT_SET_SCALE, scales[i], 0, 1);
    }
    gdi_line(hdc, gx + 1, cy + 206, gx + gw - 1, cy + 206, pal->card_border, 1);

    /* Row 5: Voice Identity / Coaching Goal */
    gdi_draw_rect_w(hdc, gx + 14, cy + 211, gw - 332, 28, vga_desk_str(li, DS_SET_IDENTITY), g_fnt_bold, pal->text, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    static const int id_keys[3] = {DS_ONB_FEMALE, DS_ONB_MALE, DS_ONB_NB};
    static const char *const id_codes[3] = {"female", "male", "nonbinary"};
    uint32_t nb_btn = dark ? rgb(139, 92, 246) : rgb(124, 58, 237);
    uint32_t nb_btn_h = dark ? rgb(124, 58, 237) : rgb(109, 40, 217);
    for (int i = 0; i < 3; ++i) {
        int sel = (strcmp(g_identity, id_codes[i]) == 0);
        uint32_t abg = (i == 0) ? pal->female : ((i == 1) ? pal->primary_bg : nb_btn);
        uint32_t ahov = (i == 0) ? blend_rgb(pal->female, rgb(255, 255, 255), 0.14) : ((i == 1) ? pal->primary_hov : nb_btn_h);
        draw_btn(hdc, gx + gw - 314 + i * 102, cy + 211, 96, 28, 7, vga_desk_str(li, id_keys[i]), 0,
                 sel ? abg : pal->sec_bg, sel ? ahov : pal->sec_hov, sel ? abg : pal->card_border, 0,
                 sel ? rgb(255, 255, 255) : pal->text, g_fnt_small, ACT_ID_SELECT, i + 1, 0, 1);
    }
    cy += 254;

    /* GROUP 2: Audio Input & Output Devices (4 rows x 38px = 152px) */
    gdi_text_w(hdc, gx + 4, cy, vga_ui(li, U_SET_GRP2), g_fnt_bold, pal->text);
    cy += 19;
    gdi_round_rect(hdc, gx, cy, gw, 152, 12, pal->card_bg, pal->card_border, 1);

    /* Row 1: Standard Input Device */
    gdi_draw_rect_w(hdc, gx + 14, cy + 5, gw - 292, 28, vga_ui(li, U_SET_MIC), g_fnt_bold, pal->text, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    draw_btn(hdc, gx + gw - 270, cy + 5, 28, 28, 6, "<", 0, pal->sec_bg, pal->sec_hov, pal->card_border, 0, pal->text, g_fnt_bold, ACT_SET_MIC_PREV, 0, 0, 1);
    gdi_round_rect(hdc, gx + gw - 238, cy + 5, 194, 28, 6, pal->win_bg, pal->card_border, 1);
    gdi_draw_rect_w(hdc, gx + gw - 234, cy + 5, 186, 28, g_in_dev_names[g_mic_dev_idx], g_fnt_small, pal->text, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    draw_btn(hdc, gx + gw - 40,  cy + 5, 28, 28, 6, ">", 0, pal->sec_bg, pal->sec_hov, pal->card_border, 0, pal->text, g_fnt_bold, ACT_SET_MIC_NEXT, 0, 0, 1);
    gdi_line(hdc, gx + 1, cy + 38, gx + gw - 1, cy + 38, pal->card_border, 1);

    /* Row 2: Standard Output Device */
    gdi_draw_rect_w(hdc, gx + 14, cy + 43, gw - 292, 28, vga_ui(li, U_SET_OUT), g_fnt_bold, pal->text, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    draw_btn(hdc, gx + gw - 270, cy + 43, 28, 28, 6, "<", 0, pal->sec_bg, pal->sec_hov, pal->card_border, 0, pal->text, g_fnt_bold, ACT_SET_OUT_PREV, 0, 0, 1);
    gdi_round_rect(hdc, gx + gw - 238, cy + 43, 194, 28, 6, pal->win_bg, pal->card_border, 1);
    gdi_draw_rect_w(hdc, gx + gw - 234, cy + 43, 186, 28, g_out_dev_names[g_out_dev_idx], g_fnt_small, pal->text, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    draw_btn(hdc, gx + gw - 40,  cy + 43, 28, 28, 6, ">", 0, pal->sec_bg, pal->sec_hov, pal->card_border, 0, pal->text, g_fnt_bold, ACT_SET_OUT_NEXT, 0, 0, 1);
    gdi_line(hdc, gx + 1, cy + 76, gx + gw - 1, cy + 76, pal->card_border, 1);

    /* Row 3: Auto-Boost Quiet Audio Toggle */
    gdi_draw_rect_w(hdc, gx + 14, cy + 82, gw - 84, 26, vga_ui(li, U_SET_BOOST), g_fnt_bold, pal->text, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    add_hit(gx + gw - 62, cy + 82, 48, 26, ACT_SET_BOOST, 0, 0);
    gdi_round_rect(hdc, gx + gw - 62, cy + 82, 48, 26, 24, g_auto_boost ? pal->primary_bg : pal->sec_bg, pal->card_border, 0);
    gdi_circle(hdc, g_auto_boost ? (gx + gw - 27) : (gx + gw - 49), cy + 95, 10, rgb(255, 255, 255), rgb(255, 255, 255), 0);
    gdi_line(hdc, gx + 1, cy + 114, gx + gw - 1, cy + 114, pal->card_border, 1);

    /* Row 4: Refresh Devices */
    gdi_draw_rect_w(hdc, gx + 14, cy + 119, gw - 142, 28, vga_ui(li, U_SET_REFR), g_fnt_bold, pal->text, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    draw_btn(hdc, gx + gw - 120, cy + 119, 108, 28, 7, vga_ui(li, U_REFR_BTN), 0, pal->sec_bg, pal->sec_hov, pal->card_border, 0, pal->text, g_fnt_small, ACT_SET_REFRESH_DEV, 0, 0, 1);
    cy += 162;

    /* GROUP 3: Live Recording & Self-Explanatory Room Noise Filter */
    gdi_text_w(hdc, gx + 4, cy, vga_ui(li, U_SET_GRP3), g_fnt_bold, pal->text);
    cy += 19;
    int g3_h = 188;
    gdi_round_rect(hdc, gx, cy, gw, g3_h, 12, pal->card_bg, pal->card_border, 1);

    /* Row 1: Auto-stop timer */
    static const int stops[5] = {0, 10, 15, 30, 60};
    int ax = gx + gw - 12 - (64 + 4 + 4 * 52);
    gdi_draw_rect_w(hdc, gx + 14, cy + 6, ax - (gx + 22), 28, vga_ui(li, U_SET_AUTO), g_fnt_bold, pal->text, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    for (int i = 0; i < 5; ++i) {
        char sl[24];
        if (stops[i] == 0) snprintf(sl, sizeof(sl), "%s", vga_ui(li, U_MANUAL));
        else snprintf(sl, sizeof(sl), "%ds", stops[i]);
        int bw = (i == 0) ? 64 : 48;
        int sel = (g_auto_stop_s == stops[i]);
        draw_btn(hdc, ax, cy + 6, bw, 28, 7, sl, 0, sel ? pal->primary_bg : pal->sec_bg, sel ? pal->primary_hov : pal->sec_hov, pal->card_border, 0, sel ? rgb(255, 255, 255) : pal->text, g_fnt_small, ACT_SET_AUTOSTOP, stops[i], 0, 1);
        ax += bw + 4;
    }
    gdi_line(hdc, gx + 1, cy + 40, gx + gw - 1, cy + 40, pal->card_border, 1);

    /* Row 2: Understandable 3-level Background Noise & Silence Filter */
    gdi_text_w(hdc, gx + 14, cy + 46, vga_ui(li, U_SET_GATE), g_fnt_bold, pal->text);
    gdi_draw_rect_w(hdc, gx + 14, cy + 64, gw - 28, 16, vga_ui(li, U_SET_GATE_SUB), g_fnt_small, pal->muted, DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS);

    static const int g_keys[3] = {U_GATE_0, U_GATE_1, U_GATE_2};
    for (int i = 0; i < 3; ++i) {
        int oy = cy + 86 + i * 32;
        int sel = (g_gate_idx == i);
        int idx = add_hit(gx + 14, oy, gw - 28, 28, ACT_SET_GATE, i, 0);
        int hov = (idx >= 0 && g_hover_idx == idx);
        gdi_round_rect(hdc, gx + 14, oy, gw - 28, 28, 8, sel ? pal->sum_bg : (hov ? pal->sec_bg : pal->win_bg), sel ? pal->primary_bg : pal->card_border, 1);
        gdi_circle(hdc, gx + 30, oy + 14, 6, sel ? pal->primary_bg : pal->win_bg, sel ? pal->primary_bg : pal->muted, 2);
        if (sel) gdi_circle(hdc, gx + 30, oy + 14, 3, rgb(255, 255, 255), rgb(255, 255, 255), 0);
        gdi_draw_rect_w(hdc, gx + 44, oy, gw - 66, 28, vga_ui(li, g_keys[i]), g_fnt_small, sel ? pal->text : pal->muted, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    }

    cy += g3_h + 12;
    draw_btn(hdc, gx, cy, gw, 34, 10, vga_desk_str(li, DS_RESET_DEF), 0,
             pal->sec_bg, pal->sec_hov, pal->card_border, 1, pal->coral, g_fnt_bold, ACT_RESET_SETTINGS, 0, 0, 1);

    g_hit_clip_on = 0;
    draw_modal_scrollbar(hdc, mx, mw, body_top, body_h, pal);
    vga_clip_pop(hdc, sv_set, 0, 0, W, H);
}

static __attribute__((noinline)) void paint_help_modal(VgaCtx hdc, int W, int H, const ThemePal *pal, int li) {
    int mw = (W - 40 < 580) ? (W - 40) : 580;
    int mh = (H - 36 < 606) ? (H - 36) : 606;
    if (mh < 280) mh = H - 16;
    int mx = (W - mw) / 2, my = (H - mh) / 2;
    if (my < 18) my = 18;
    int dark = (strcmp(g_theme, "dark") == 0);

    gdi_dim_backdrop(0, W, H, dark);
    add_hit(0, 0, W, H, ACT_CLOSE_HELP, 0, 0);
    gdi_radiance_card(hdc, mx, my, mw, mh, 16, pal->win_bg, pal->card_border, 2, pal, 0.90);
    add_hit(mx, my, mw, mh, ACT_NONE, 0, 0);

    gdi_draw_rect_w(hdc, mx, my + 12, mw, 28, vga_ui(li, U_HELP_TITLE), g_fnt_h2, pal->text, DT_CENTER | DT_SINGLELINE);
    int c_idx = add_hit(mx + mw - 42, my + 12, 28, 28, ACT_CLOSE_HELP, 0, 0);
    int c_hov = (c_idx >= 0 && g_hover_idx == c_idx);
    double hcx = (double)(mx + mw - 28), hcy = (double)(my + 26);
    gdi_circle_f(hcx, hcy, 13.0, c_hov ? pal->coral : pal->sec_bg, pal->sec_bg, 0.0, 1.0);
    gdi_line_aa(hcx - 4.0, hcy - 4.0, hcx + 4.0, hcy + 4.0, c_hov ? rgb(255, 255, 255) : pal->text, 1.7, 1.0);
    gdi_line_aa(hcx - 4.0, hcy + 4.0, hcx + 4.0, hcy - 4.0, c_hov ? rgb(255, 255, 255) : pal->text, 1.7, 1.0);

    int gx = mx + 22, gw = mw - 44;
    static const int gt_keys[3] = {U_G1_T, U_G2_T, U_G3_T};
    static const int gs_keys[3] = {U_G1_S, U_G2_S, U_G3_S};
    int gh_rows[3], g2_h = 0;
    for (int i = 0; i < 3; ++i) {
        int bh = gdi_measure_wrapped_h(hdc, vga_ui(li, gs_keys[i]), gw - 28, g_fnt_small);
        int ih = 28 + bh + 10;
        if (ih < 62) ih = 62;
        gh_rows[i] = ih;
        g2_h += ih;
    }
    int g1_h = 140;
    int total_h = 128 + 20 + g1_h + 14 + 20 + g2_h + 12;

    int body_top = my + 44, body_bot = my + mh - 52, body_h = body_bot - body_top;
    double ms = clamp_modal_scroll(total_h, body_h);
    int sv_help = vga_clip_push(hdc, mx + 2, body_top, mx + mw - 2, body_bot);
    int by = body_top + 2 - (int)ms;

    /* App Icon Badge + Title + Version & Author Pills */
    draw_app_icon_badge(hdc, mx + (mw - 54) / 2, by, 54, pal);
    gdi_draw_rect_w(hdc, mx + 20, by + 60, mw - 40, 26,
                    vga_ui(li, U_APP_TITLE),
                    g_fnt_h2, pal->text, DT_CENTER | DT_SINGLELINE | DT_END_ELLIPSIS);

    int pill_y = by + 90;
    const char *ver_s = "Version " VGA_APP_VERSION;
    const char *auth_s = vga_ui(li, U_AUTHOR_BADGE);
    int vw = gdi_measure_text_w(hdc, ver_s, g_fnt_small) + 26; if (vw < 108) vw = 108;
    int aw = gdi_measure_text_w(hdc, auth_s, g_fnt_small) + 26; if (aw < 156) aw = 156;
    if (vw + 12 + aw > mw - 24) {
        int cap_p = mw - 36;
        if (vw > cap_p / 2) vw = cap_p / 2;
        aw = cap_p - vw;
    }
    int px_start = mx + (mw - (vw + 12 + aw)) / 2;

    gdi_round_rect(hdc, px_start, pill_y, vw, 24, 18, pal->green_bg, pal->green, 1);
    gdi_draw_rect_w(hdc, px_start + 6, pill_y, vw - 12, 24, ver_s, g_fnt_small, pal->green, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);

    uint32_t ap_bg = dark ? pal->purple_bg : rgb(237, 228, 254);
    gdi_round_rect(hdc, px_start + vw + 12, pill_y, aw, 24, 18, ap_bg, pal->purple_txt, 1);
    gdi_draw_rect_w(hdc, px_start + vw + 18, pill_y, aw - 12, 24,
                    auth_s,
                    g_fnt_small, pal->purple_txt, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);

    int cy = by + 128;

    /* Group 1: About & Credits */
    gdi_text_w(hdc, gx + 4, cy, vga_ui(li, U_HELP_ABOUT), g_fnt_bold, pal->text);
    cy += 20;
    gdi_round_rect(hdc, gx, cy, gw, g1_h, 12, pal->card_bg, pal->card_border, 1);
    static const int ak_keys[4] = {U_HELP_APP_K, U_HELP_VER_K, U_HELP_AUTH_K, U_HELP_ENG_K};
    const char *av[4] = {vga_ui(li, U_APP_TITLE), VGA_APP_VERSION, "N3K0CH1", vga_ui(li, U_HELP_ENG_V)};
    int k_w = (int)(gw * 0.40);
    int v_x = gx + k_w + 10, v_w = gw - k_w - 24;
    for (int i = 0; i < 4; ++i) {
        int row_h = (i == 3) ? 44 : 32;
        int ry = cy + i * 32;
        if (i > 0) gdi_line(hdc, gx + 1, ry, gx + gw - 1, ry, pal->card_border, 1);
        gdi_draw_rect_w(hdc, gx + 14, ry, k_w - 14, row_h, vga_ui(li, ak_keys[i]), g_fnt_bold, pal->text, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
        gdi_draw_rect_w(hdc, v_x, ry + 2, v_w, row_h - 4, av[i], g_fnt_small, pal->muted, DT_RIGHT | DT_VCENTER | ((i == 3) ? DT_WORDBREAK : (DT_SINGLELINE | DT_END_ELLIPSIS)));
    }
    cy += g1_h + 14;

    /* Group 2: Quick User Guide */
    gdi_text_w(hdc, gx + 4, cy, vga_ui(li, U_HELP_GUIDE), g_fnt_bold, pal->text);
    cy += 20;
    gdi_round_rect(hdc, gx, cy, gw, g2_h, 12, pal->card_bg, pal->card_border, 1);
    int ry = cy;
    for (int i = 0; i < 3; ++i) {
        int ih = gh_rows[i];
        if (i > 0) gdi_line(hdc, gx + 1, ry, gx + gw - 1, ry, pal->card_border, 1);
        gdi_draw_rect_w(hdc, gx + 14, ry + 7, gw - 28, 18, vga_ui(li, gt_keys[i]), g_fnt_bold, pal->text, DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS);
        gdi_draw_rect_w(hdc, gx + 14, ry + 27, gw - 28, ih - 32, vga_ui(li, gs_keys[i]), g_fnt_small, pal->muted, DT_LEFT | DT_WORDBREAK);
        ry += ih;
    }

    draw_modal_scrollbar(hdc, mx, mw, body_top, body_h, pal);
    vga_clip_pop(hdc, sv_help, 0, 0, W, H);

    draw_btn(hdc, mx + (mw - 120) / 2, my + mh - 44, 120, 32, 32, vga_ui(li, U_CLOSE), 0,
             pal->primary_bg, pal->primary_hov, pal->primary_bg, 0, rgb(255, 255, 255), g_fnt_bold, ACT_CLOSE_HELP, 0, 0, 1);
}

/* Startup Identity / Voice Goal Picker Modal (blocking on initial launch; closable once confirmed) */
static __attribute__((noinline)) void paint_onboarding_modal(VgaCtx hdc, int W, int H, const ThemePal *pal, int li) {
    int mw = (W - 40 < 540) ? (W - 40) : 540;
    int gw = mw - 44;
    int dark = (strcmp(g_theme, "dark") == 0);
    uint32_t nb_col = dark ? rgb(139, 92, 246) : rgb(124, 58, 237);

    const char *title_s = vga_desk_str(li, DS_ONB_TITLE);
    const char *sub_s   = vga_desk_str(li, DS_ONB_SUB);
    static const int t_keys[3] = {DS_ONB_FEMALE, DS_ONB_MALE, DS_ONB_NB};
    static const int d_keys[3] = {DS_ONB_FEMALE_DESC, DS_ONB_MALE_DESC, DS_ONB_NB_DESC};
    static const char *const id_codes[3] = {"female", "male", "nonbinary"};

    int th = gdi_measure_wrapped_h(hdc, title_s, gw, g_fnt_h2);
    int sh = gdi_measure_wrapped_h(hdc, sub_s, gw, g_fnt_small);
    int ch[3], cards_tot = 0;
    for (int i = 0; i < 3; ++i) {
        int dh = gdi_measure_wrapped_h(hdc, vga_desk_str(li, d_keys[i]), gw - 62, g_fnt_small);
        ch[i] = 36 + dh + 12;
        if (ch[i] < 60) ch[i] = 60;
        cards_tot += ch[i] + ((i < 2) ? 10 : 0);
    }
    int total_h = 44 + 8 + th + 6 + sh + 16 + cards_tot + 8;
    int mh = 46 + total_h + 12;
    if (mh > H - 24) mh = H - 24;
    if (mh < 240) mh = H - 16;
    int mx = (W - mw) / 2, my = (H - mh) / 2;
    if (my < 12) my = 12;

    gdi_dim_backdrop(0, W, H, dark);
    add_hit(0, 0, W, H, g_identity_confirmed ? ACT_CLOSE_ONBOARDING : ACT_NONE, 0, 0);
    gdi_radiance_card(hdc, mx, my, mw, mh, 18, pal->win_bg, pal->card_border, 2, pal, 1.05);
    add_hit(mx, my, mw, mh, ACT_NONE, 0, 0);

    /* Top-left language dropdown button + top-right optional Close button */
    char lang_lbl[48];
    snprintf(lang_lbl, sizeof(lang_lbl), "%s  ▾", VGA_LANG_NAMES[li]);
    int lw = gdi_measure_text_w(hdc, lang_lbl, g_fnt_small) + 26;
    if (lw < 90) lw = 90;
    if (lw > 142) lw = 142;
    g_onb_lang_x = mx + 16;
    g_onb_lang_y = my + 42;
    draw_btn(hdc, mx + 16, my + 12, lw, 26, 16, lang_lbl, 0,
             g_show_onb_lang_menu ? pal->tab_act : pal->sec_bg, pal->sec_hov,
             g_show_onb_lang_menu ? pal->primary_bg : pal->card_border, 1, pal->text, g_fnt_small,
             ACT_TOGGLE_ONB_LANG_MENU, 0, 0, 1);

    if (g_identity_confirmed) {
        int c_idx = add_hit(mx + mw - 42, my + 12, 28, 28, ACT_CLOSE_ONBOARDING, 0, 0);
        int c_hov = (c_idx >= 0 && g_hover_idx == c_idx);
        double ocx = (double)(mx + mw - 28), ocy = (double)(my + 26);
        gdi_circle_f(ocx, ocy, 13.0, c_hov ? pal->coral : pal->sec_bg, pal->sec_bg, 0.0, 1.0);
        gdi_line_aa(ocx - 4.0, ocy - 4.0, ocx + 4.0, ocy + 4.0, c_hov ? rgb(255, 255, 255) : pal->text, 1.7, 1.0);
        gdi_line_aa(ocx - 4.0, ocy + 4.0, ocx + 4.0, ocy - 4.0, c_hov ? rgb(255, 255, 255) : pal->text, 1.7, 1.0);
    }

    int body_top = my + 46, body_bot = my + mh - 12, body_h = body_bot - body_top;
    double ms = clamp_modal_scroll(total_h, body_h);
    int sv_onb = vga_clip_push(hdc, mx + 2, body_top, mx + mw - 2, body_bot);
    g_hit_clip_on = 1; g_hit_clip_y0 = body_top; g_hit_clip_y1 = body_bot;

    int cy = body_top - (int)ms;
    draw_app_icon_badge(hdc, mx + (mw - 44) / 2, cy, 44, pal);
    cy += 52;
    gdi_draw_rect_w(hdc, mx + 22, cy, gw, th + 4, title_s, g_fnt_h2, pal->text, DT_CENTER | DT_WORDBREAK);
    cy += th + 6;
    gdi_draw_rect_w(hdc, mx + 22, cy, gw, sh + 4, sub_s, g_fnt_small, pal->muted, DT_CENTER | DT_WORDBREAK);
    cy += sh + 16;

    for (int i = 0; i < 3; ++i) {
        int gx = mx + 22;
        int sel = (g_identity_confirmed && strcmp(g_identity, id_codes[i]) == 0);
        uint32_t acc = (i == 0) ? pal->female : ((i == 1) ? pal->male : nb_col);
        int idx = add_hit(gx, cy, gw, ch[i], ACT_ONB_PICK, i + 1, 0);
        int hov = (idx >= 0 && g_hover_idx == idx);
        uint32_t fill = sel ? blend_rgb(pal->card_bg, acc, 0.16) : (hov ? pal->sec_hov : pal->card_bg);
        gdi_round_rect(hdc, gx, cy, gw, ch[i], 12, fill, (sel || hov) ? acc : pal->card_border, sel ? 2 : 1);
        double dcx = (double)(gx + 24), dcy = (double)cy + (double)ch[i] * 0.5;
        gdi_circle_f(dcx, dcy, 9.0, acc, acc, 0.0, 1.0);
        if (sel) {
            gdi_circle_f(dcx, dcy, 3.6, rgb(255, 255, 255), rgb(255, 255, 255), 0.0, 1.0);
        }
        gdi_draw_rect_w(hdc, gx + 44, cy + 10, gw - 62, 22, vga_desk_str(li, t_keys[i]), g_fnt_bold, pal->text, DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS);
        gdi_draw_rect_w(hdc, gx + 44, cy + 33, gw - 62, ch[i] - 42, vga_desk_str(li, d_keys[i]), g_fnt_small, pal->muted, DT_LEFT | DT_WORDBREAK);
        cy += ch[i] + 10;
    }

    g_hit_clip_on = 0;
    draw_modal_scrollbar(hdc, mx, mw, body_top, body_h, pal);
    vga_clip_pop(hdc, sv_onb, 0, 0, W, H);
}

static __attribute__((noinline)) void paint_onb_lang_popover(VgaCtx hdc, int W, int H, const ThemePal *pal, int li) {
    int pw = 292, ph = 186;
    int px = g_onb_lang_x;
    int py = g_onb_lang_y;
    if (px + pw > W - 12) px = W - pw - 12;
    if (px < 12) px = 12;
    if (py + ph > H - 12) py = H - ph - 12;
    if (py < 12) py = 12;
    int dark = (strcmp(g_theme, "dark") == 0);

    add_hit(0, 0, W, H, ACT_CLOSE_ONB_LANG_MENU, 0, 0);
    gdi_card_shadow(hdc, px, py, pw, ph, 14, dark);
    gdi_studio_card(hdc, px, py, pw, ph, 14, pal->card_bg, pal->primary_bg, 1);
    add_hit(px, py, pw, ph, ACT_NONE, 0, 0);

    int cell_w = (pw - 24) / 2;
    for (int i = 0; i < VGA_NUM_LANGS; ++i) {
        int col = i % 2, row = i / 2;
        int rx = px + 8 + col * (cell_w + 8);
        int ry = py + 8 + row * 34;
        int sel = (i == li);
        int idx = add_hit(rx, ry, cell_w, 30, ACT_SET_LANG, i, 0);
        int hov = (idx >= 0 && g_hover_idx == idx);
        uint32_t bg = sel ? pal->primary_bg : (hov ? pal->sec_hov : pal->sec_bg);
        uint32_t fg = sel ? rgb(255, 255, 255) : pal->text;
        gdi_round_rect(hdc, rx, ry, cell_w, 30, 8, bg, sel ? pal->primary_bg : pal->card_border, sel ? 0 : 1);
        char lbl[48];
        if (sel) snprintf(lbl, sizeof(lbl), "%s  ✓", VGA_LANG_NAMES[i]);
        else snprintf(lbl, sizeof(lbl), "%s", VGA_LANG_NAMES[i]);
        gdi_draw_rect_w(hdc, rx + 8, ry, cell_w - 16, 30, lbl, sel ? g_fnt_bold : g_fnt_small, fg,
                        DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    }
}

/* -------------------------------------------------------------------------
   Unified Export Popover Menu, Toast Notifications & 1400x1540 PNG Report Card
   ------------------------------------------------------------------------- */
static __attribute__((noinline)) void paint_export_popover(VgaCtx hdc, int W, int H, const ThemePal *pal, int li) {
    int pw = 368, ph = 286;
    int px = g_export_btn_x + g_export_btn_w - pw;
    if (px + pw > W - 12) px = W - pw - 12;
    if (px < 12) px = 12;
    int py = 54;
    int dark = (strcmp(g_theme, "dark") == 0);

    add_hit(0, 0, W, H, ACT_CLOSE_EXPORT_MENU, 0, 0);
    gdi_card_shadow(hdc, px, py, pw, ph, 14, dark);
    gdi_round_rect(hdc, px, py, pw, ph, 14, pal->card_bg, pal->card_border, 1);
    add_hit(px, py, pw, ph, ACT_NONE, 0, 0);

    /* Context strip: active clip name + WAV Boost indicator */
    int sy = py + 10;
    const char *boost_s = vga_desk_str(li, g_auto_boost ? DS_BOOST_ON : DS_BOOST_OFF);
    int bw_pill = gdi_measure_text_w(hdc, boost_s, g_fnt_small) + 18;
    if (bw_pill < 96) bw_pill = 96;
    if (bw_pill > 142) bw_pill = 142;
    gdi_round_rect(hdc, px + 10, sy, pw - 20, 32, 8, pal->win_bg, pal->card_border, 1);
    int live_exp = ((g_mode == MODE_LIVE && g_live_len >= 4410) || (g_play_n <= 0 && g_live_len >= 4410));
    const char *clip_lbl = live_exp ? vga_ui(li, U_LIVE_RECORD) : ((g_has_result && g_res.filename[0]) ? g_res.filename : vga_ui(li, U_LIVE_RECORD));
    gdi_draw_rect_w(hdc, px + 18, sy, pw - bw_pill - 36, 32, clip_lbl, g_fnt_small, pal->text, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    gdi_round_rect(hdc, px + pw - bw_pill - 14, sy + 5, bw_pill, 22, 18,
                   g_auto_boost ? pal->green_bg : pal->sec_bg, g_auto_boost ? pal->green : pal->card_border, 1);
    gdi_draw_rect_w(hdc, px + pw - bw_pill - 14, sy + 5, bw_pill, 22, boost_s, g_fnt_small,
                   g_auto_boost ? pal->green : pal->muted, DT_CENTER | DT_VCENTER | DT_SINGLELINE);

    int can_aud = (g_play_n > 0 || g_live_len >= 4410);
    int can_rep = g_has_result;

    const struct {
        int act, icon, enabled, t_k, s_k;
    } items[3] = {
        {ACT_EXPORT_AUDIO, 13, can_aud, U_EXP_AUDIO_T, U_EXP_AUDIO_S},
        {ACT_EXPORT_IMAGE, 14, can_rep, U_EXP_IMG_T,   U_EXP_IMG_S},
        {ACT_EXPORT_MD,    15, can_rep, U_EXP_TXT_T,   U_EXP_TXT_S}
    };

    for (int i = 0; i < 3; ++i) {
        int ry = py + 50 + i * 58;
        int en = items[i].enabled;
        int idx = en ? add_hit(px + 8, ry, pw - 16, 54, items[i].act, 0, 0) : -1;
        int hov = (idx >= 0 && g_hover_idx == idx);
        if (hov) gdi_round_rect(hdc, px + 8, ry, pw - 16, 54, 10, pal->sec_hov, pal->card_border, 1);

        uint32_t badge_bg = (i == 0) ? pal->male_bg : ((i == 1) ? pal->female_bg : pal->green_bg);
        uint32_t badge_fg = (i == 0) ? pal->male    : ((i == 1) ? pal->female    : pal->green);
        if (!en) { badge_bg = pal->sec_bg; badge_fg = pal->muted; }

        gdi_round_rect(hdc, px + 18, ry + 11, 32, 32, 8, badge_bg, badge_bg, 0);
        draw_adw_icon(hdc, items[i].icon, px + 34, ry + 27, badge_fg, badge_bg);

        gdi_draw_rect_w(hdc, px + 60, ry + 9, pw - 78, 18, vga_ui(li, items[i].t_k), g_fnt_bold, en ? pal->text : pal->muted, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
        gdi_draw_rect_w(hdc, px + 60, ry + 28, pw - 78, 16, vga_ui(li, items[i].s_k), g_fnt_small, pal->muted, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    }

    gdi_line(hdc, px + 14, py + 228, px + pw - 14, py + 228, pal->card_border, 1);

    int jy = py + 234;
    int j_idx = can_rep ? add_hit(px + 8, jy, pw - 16, 44, ACT_EXPORT_JSON, 0, 0) : -1;
    int j_hov = (j_idx >= 0 && g_hover_idx == j_idx);
    if (j_hov) gdi_round_rect(hdc, px + 8, jy, pw - 16, 44, 10, pal->sec_hov, pal->card_border, 1);
    uint32_t jbg = can_rep ? pal->purple_bg : pal->sec_bg;
    uint32_t jfg = can_rep ? pal->purple_txt : pal->muted;
    gdi_round_rect(hdc, px + 18, jy + 8, 32, 28, 8, jbg, jbg, 0);
    gdi_draw_rect_w(hdc, px + 18, jy + 8, 32, 28, "{ }", g_fnt_small, jfg, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
    gdi_draw_rect_w(hdc, px + 60, jy + 5, pw - 78, 17, vga_ui(li, U_EXP_JSON_T), g_fnt_bold, can_rep ? pal->text : pal->muted, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    gdi_draw_rect_w(hdc, px + 60, jy + 22, pw - 78, 16, vga_ui(li, U_EXP_JSON_S), g_fnt_small, pal->muted, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
}

static __attribute__((noinline)) void paint_toast(VgaCtx hdc, int W, int H, const ThemePal *pal) {
    const char *msg = NULL;
    int is_err = 0;
    if (g_toast_msg[0] && vga_now_ms() < g_toast_until_ms) {
        msg = g_toast_msg;
        is_err = g_toast_is_err;
    } else if (g_error_msg[0]) {
        msg = g_error_msg;
        is_err = 1;
    }
    if (!msg || !msg[0]) return;

    int dark = (strcmp(g_theme, "dark") == 0);
    int tw = gdi_measure_text_w(hdc, msg, g_fnt_bold) + 54;
    if (tw < 240) tw = 240;
    if (tw > W - 64) tw = W - 64;
    int th = 38, tx = (W - tw) / 2, ty = H - 58;
    uint32_t bg = is_err ? pal->coral_bg : pal->green_bg;
    uint32_t fg = is_err ? pal->coral    : pal->green;

    gdi_card_shadow(hdc, tx, ty, tw, th, 20, dark);
    gdi_round_rect(hdc, tx, ty, tw, th, 20, bg, fg, 1);
    add_hit(tx, ty, tw, th, ACT_DISMISS_TOAST, 0, 0);
    gdi_circle_f((double)(tx + 18), (double)(ty + th / 2), 4.5, fg, fg, 0.0, 1.0);
    gdi_draw_rect_w(hdc, tx + 28, ty, tw - 40, th, msg, g_fnt_bold, pal->text, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
}

static __attribute__((noinline)) void paint_report_metrics_strip(
    VgaCtx hdc, int mx, int mw, int y, const ThemePal *pal, int li
) {
    int gap = 16;
    int cw = (mw - 3 * gap) / 4;
    int ch = 148;
    const char *na_s = vga_ui(li, U_NA);
    char l1[96], l2[96], l3[96], l4[96];

    const uint32_t acc_rep[4] = {pal->female, pal->primary_bg, pal->mint, pal->male};
    for (int c = 0; c < 4; ++c) {
        int cx = mx + c * (cw + gap);
        gdi_studio_card(hdc, cx, y, cw, ch, 12, pal->card_bg, pal->card_border, 1);
        gdi_round_rect(hdc, cx + 14, y + 1, cw - 28, 3, 2, acc_rep[c], acc_rep[c], 0);
        const char *title = "";
        l1[0] = l2[0] = l3[0] = l4[0] = '\0';

        if (c == 0) {
            title = vga_ui(li, U_AX_PITCH);
            char note[16]; vga_hz_to_note(g_res.f0_median, note, sizeof(note));
            snprintf(l1, sizeof(l1), "%s: %.1f Hz (%s)", VGA_MD_LBL[5][li], g_res.f0_median, note);
            snprintf(l2, sizeof(l2), "Ø / SD: %.1f / ±%.1f Hz", g_res.f0_mean, g_res.f0_std_hz);
            snprintf(l3, sizeof(l3), "P10–P90: %.0f–%.0f Hz", g_res.f0_p10, g_res.f0_p90);
            snprintf(l4, sizeof(l4), "P25–P75: %.1f–%.1f Hz", g_res.f0_p25, g_res.f0_p75);
        } else if (c == 1) {
            title = vga_ui(li, U_AX_VTL);
            char s1[20], s2[20], s3[20], s4[20], vts[24], dfs[20];
            fmt_hz_opt(g_res.f1_median, na_s, s1, sizeof(s1));
            fmt_hz_opt(g_res.f2_median, na_s, s2, sizeof(s2));
            fmt_hz_opt(g_res.f3_median, na_s, s3, sizeof(s3));
            fmt_hz_opt(g_res.f4_median, na_s, s4, sizeof(s4));
            if (g_res.vtl_cm > 0.0) snprintf(vts, sizeof(vts), "%.2f cm", g_res.vtl_cm);
            else snprintf(vts, sizeof(vts), "%s", na_s);
            fmt_hz_opt(g_res.delta_f_hz, na_s, dfs, sizeof(dfs));
            snprintf(l1, sizeof(l1), "F1 / F2: %s / %s", s1, s2);
            snprintf(l2, sizeof(l2), "F3 / F4: %s / %s", s3, s4);
            snprintf(l3, sizeof(l3), "VTL / ΔF: %s | %s", vts, dfs);
            snprintf(l4, sizeof(l4), "%s: %d", vga_ui(li, U_AX_VOWEL), g_res.clean_vowel_frames);
        } else if (c == 2) {
            title = vga_ui(li, U_AX_SOFT);
            char hs[24], hnrs[20], sc[20];
            if (g_res.has_h1_h2) snprintf(hs, sizeof(hs), "%+.2f dB", g_res.h1_h2_median_db);
            else snprintf(hs, sizeof(hs), "%s", na_s);
            if (g_res.hnr_median_db > -90.0) snprintf(hnrs, sizeof(hnrs), "%.1f dB", g_res.hnr_median_db);
            else snprintf(hnrs, sizeof(hnrs), "%s", na_s);
            fmt_hz_opt(g_res.sibilant_cog_hz, na_s, sc, sizeof(sc));
            snprintf(l1, sizeof(l1), "H1–H2: %s", hs);
            snprintf(l2, sizeof(l2), "HNR: %s", hnrs);
            snprintf(l3, sizeof(l3), "%s: %s (%d)", vga_ui(li, U_AX_SIB), sc, g_res.sibilant_frames);
            snprintf(l4, sizeof(l4), "Jitter / Fry: %.2f%% / %.1f%%", g_res.jitter_local_pct, g_res.vocal_fry_pct);
        } else {
            title = vga_ui(li, U_DET_SEC1);
            if (title[0] == '1' && title[1] == '.' && title[2] == ' ') title += 3;
            snprintf(l1, sizeof(l1), "%s / %s · %d Hz", g_res.format_name, g_res.codec, g_res.orig_sr);
            snprintf(l2, sizeof(l2), "%.2fs (%s %.2fs)", g_res.analyzed_duration_s, vga_ui(li, U_VOICED_WORD), g_res.voiced_duration_s);
            snprintf(l3, sizeof(l3), "SNR / BW: %.1f dB | ~%d Hz", g_res.snr_db, g_res.effective_bandwidth_hz);
            snprintf(l4, sizeof(l4), "Peak / RMS: %.1f / %.1f dBFS", g_res.orig_peak_dbfs, g_res.orig_rms_dbfs);
        }

        gdi_draw_rect_w(hdc, cx + 14, y + 12, cw - 28, 20, title, g_fnt_title, pal->text, DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS);
        gdi_line(hdc, cx + 14, y + 36, cx + cw - 14, y + 36, pal->card_border, 1);
        gdi_draw_rect_w(hdc, cx + 14, y + 44, cw - 28, 18, l1, g_fnt_small, pal->text,  DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS);
        gdi_draw_rect_w(hdc, cx + 14, y + 66, cw - 28, 18, l2, g_fnt_small, pal->muted, DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS);
        gdi_draw_rect_w(hdc, cx + 14, y + 88, cw - 28, 18, l3, g_fnt_small, pal->muted, DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS);
        gdi_draw_rect_w(hdc, cx + 14, y + 110, cw - 28, 18, l4, g_fnt_small, pal->muted, DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS);
    }
}

static __attribute__((noinline)) void paint_report_image(
    VgaCtx hdc, int W, int H, const ThemePal *pal, int li, const char *date_str
) {
    ensure_scratch();
    g_painting_export = 1;
    set_sw_clip(0, 0, W, H);
    gdi_fill_rect(hdc, 0, 0, W, H, pal->win_bg);
    gdi_ambient_aurora(W, H, pal);

    int mx = 32, mw = W - 64;
    int y = 22;

    /* 1. Top Header Strip (Title, Version, Date/Time, File) */
    gdi_studio_card(hdc, mx, y, mw, 74, 14, pal->header_bg, pal->card_border, 1);
    draw_app_icon_badge(hdc, mx + 14, y + 13, 48, pal);
    gdi_text_w(hdc, mx + 74, y + 14, vga_ui(li, U_APP_TITLE), g_fnt_h2, pal->text);

    char sub[192];
    snprintf(sub, sizeof(sub), "%s  ·  %.160s", VGA_APP_VERSION, g_res.filename);
    gdi_draw_rect_w(hdc, mx + 74, y + 40, mw / 2 - 40, 20, sub, g_fnt_small, pal->muted, DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS);

    char dbadge[96];
    snprintf(dbadge, sizeof(dbadge), "%s: %s", vga_ui(li, U_RPT_DATE), (date_str && date_str[0]) ? date_str : "--");
    gdi_draw_rect_w(hdc, mx + mw / 2, y + 16, mw / 2 - 18, 22, dbadge, g_fnt_bold, pal->mint, DT_RIGHT | DT_SINGLELINE);
    char meta_r[128];
    snprintf(meta_r, sizeof(meta_r), "%.1fs (%s %.1fs)  |  %d Hz  |  SNR %.1f dB",
             g_res.analyzed_duration_s, vga_ui(li, U_VOICED_WORD), g_res.voiced_duration_s, g_res.orig_sr, g_res.snr_db);
    gdi_draw_rect_w(hdc, mx + mw / 2, y + 40, mw / 2 - 18, 20, meta_r, g_fnt_small, pal->muted, DT_RIGHT | DT_SINGLELINE);
    y += 86;

    /* 2. Verdict Hero Card (Dual Pink & Blue Radiance in Dark & Light) */
    int vh = 136;
    gdi_radiance_card(hdc, mx, y, mw, vh, 14, pal->card_bg, pal->card_border, 1, pal, 1.25);
    gdi_draw_f2m_gradient_bar(hdc, mx + 12, y + 1, mw - 24, 3, 2, pal);

    char fp_s[24], mp_s[24], note[16], clbl[96];
    snprintf(fp_s, sizeof(fp_s), "%.1f%%", g_res.female_pct);
    snprintf(mp_s, sizeof(mp_s), "%.1f%%", g_res.male_pct);
    gdi_text_w(hdc, mx + 24, y + 16, fp_s, g_fnt_hero, pal->female);
    gdi_text_w(hdc, mx + 24, y + 56, vga_ui(li, U_FEMALE_LIKELIHOOD), g_fnt_small, pal->muted);
    gdi_draw_rect_w(hdc, mx + mw - 244, y + 16, 220, 40, mp_s, g_fnt_hero, pal->male, DT_RIGHT | DT_SINGLELINE);
    gdi_draw_rect_w(hdc, mx + mw - 244, y + 56, 220, 18, vga_ui(li, U_MALE_LIKELIHOOD), g_fnt_small, pal->muted, DT_RIGHT | DT_SINGLELINE);

    const char *verd = vga_tr_verdict(g_res.scores.verdict_code, g_lang);
    const char *conf = vga_tr_conf(g_res.scores.conf_code, g_lang);
    uint32_t vc  = (g_res.female_pct >= 60.0) ? pal->female    : ((g_res.male_pct >= 60.0) ? pal->male    : pal->overlap);
    uint32_t vbg = (g_res.female_pct >= 60.0) ? pal->female_bg : ((g_res.male_pct >= 60.0) ? pal->male_bg : pal->overlap_bg);
    snprintf(clbl, sizeof(clbl), "·  %s", conf);
    int pw = gdi_measure_text_w(hdc, verd, g_fnt_small) + 32; if (pw < 136) pw = 136;
    int cw = gdi_measure_text_w(hdc, clbl, g_fnt_body);
    int px0 = mx + mw / 2 - (pw + 10 + cw) / 2;
    gdi_round_rect(hdc, px0, y + 18, pw, 26, 24, vbg, vc, 1);
    gdi_draw_rect_w(hdc, px0, y + 18, pw, 26, verd, g_fnt_small, vc, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
    gdi_text_w(hdc, px0 + pw + 10, y + 23, clbl, g_fnt_body, pal->muted);

    vga_hz_to_note(g_res.f0_median, note, sizeof(note));
    char vtl_s[24];
    if (g_res.vtl_cm > 0.0) snprintf(vtl_s, sizeof(vtl_s), "%.2f cm", g_res.vtl_cm);
    else snprintf(vtl_s, sizeof(vtl_s), "%s", vga_ui(li, U_NA));
    snprintf(clbl, sizeof(clbl), "F0 %.1f Hz (%s)  |  VTL %s  |  SNR %.1f dB",
             g_res.f0_median, note, vtl_s, g_res.snr_db);
    gdi_draw_rect_w(hdc, mx + 220, y + 52, mw - 440, 20, clbl, g_fnt_small, pal->muted, DT_CENTER | DT_SINGLELINE);

    int bar_x = mx + 24, bar_w = mw - 48, bar_y = y + 84, bar_h = 16;
    gdi_draw_f2m_gradient_bar(hdc, bar_x, bar_y, bar_w, bar_h, 8, pal);
    gdi_line(hdc, bar_x + bar_w / 2, bar_y - 2, bar_x + bar_w / 2, bar_y + bar_h + 2, pal->muted, 1);
    int nx = bar_x + (int)(vga_clamp((100.0 - g_res.female_pct) / 100.0, 0.005, 0.995) * bar_w);
    gdi_round_rect(hdc, nx - 4, bar_y - 4, 8, bar_h + 8, 3, pal->needle, pal->needle, 0);
    gdi_draw_rect_w(hdc, bar_x, bar_y + 22, bar_w / 3, 16, vga_ui(li, U_GAUGE_L), g_fnt_small, pal->female, DT_LEFT | DT_SINGLELINE);
    gdi_draw_rect_w(hdc, bar_x + bar_w / 3, bar_y + 22, bar_w / 3, 16, vga_ui(li, U_GAUGE_M), g_fnt_small, pal->muted, DT_CENTER | DT_SINGLELINE);
    gdi_draw_rect_w(hdc, bar_x + (2 * bar_w) / 3, bar_y + 22, bar_w / 3, 16, vga_ui(li, U_GAUGE_R), g_fnt_small, pal->male, DT_RIGHT | DT_SINGLELINE);
    y += vh + 12;

    /* 3. Overview Row: Summary + 5-Pillar Compact Bars (left) & 5-Corner Radar (right) */
    int rw = 340, lw = mw - rw - 14;
    vga_build_beginner_summary(&g_res, g_lang, g_sc->summary, sizeof(g_sc->summary));
    int sh_sum = gdi_measure_wrapped_h(hdc, g_sc->summary, lw - 32, g_fnt_small);
    int sum_h = sh_sum + 42;
    if (sum_h < 116) sum_h = 116;
    if (sum_h > 144) sum_h = 144;
    int ov_h = 304;
    if (sum_h > 134) ov_h = sum_h + 10 + 160;
    draw_overview_radar(hdc, mx + mw - rw, y, rw, ov_h, pal, li);

    gdi_round_rect(hdc, mx, y, lw, sum_h, 14, pal->sum_bg, pal->sum_border, 1);
    gdi_text_w(hdc, mx + 16, y + 10, vga_ui(li, U_SUMMARY_TITLE), g_fnt_title, pal->text);
    gdi_draw_rect_w(hdc, mx + 16, y + 32, lw - 32, sum_h - 38, g_sc->summary, g_fnt_small, pal->text, DT_LEFT | DT_WORDBREAK);

    int pil_y = y + sum_h + 10, pil_h = ov_h - sum_h - 10;
    gdi_round_rect(hdc, mx, pil_y, lw, pil_h, 14, pal->card_bg, pal->card_border, 1);
    int prof = get_effective_profile_mode();
    int row_step = (pil_h - 16) / 5;
    if (row_step < 26) row_step = 26;
    for (int i = 0; i < 5; ++i) {
        vga_build_pillar_text(&g_res, i, g_lang, g_expl,
                              g_sc->name, sizeof(g_sc->name), g_sc->short_n, sizeof(g_sc->short_n),
                              g_sc->status, sizeof(g_sc->status), g_sc->meas, sizeof(g_sc->meas),
                              g_sc->norms, sizeof(g_sc->norms), g_sc->interp, sizeof(g_sc->interp));
        int ry = pil_y + 8 + i * row_step;
        gdi_draw_rect_w(hdc, mx + 16, ry, 185, 22, g_sc->short_n, g_fnt_bold, pal->text, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
        gdi_draw_rect_w(hdc, mx + 206, ry, lw - 526, 22, g_sc->meas, g_fnt_small, pal->muted, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);

        int mbx = mx + lw - 310, mbw = 180;
        int has_p = g_res.scores.has_prob[i];
        double fp = g_res.scores.probs[i] * 100.0;
        if (has_p) {
            gdi_draw_f2m_gradient_bar(hdc, mbx, ry + 7, mbw, 8, 4, pal);
            int tx = mbx + (int)(vga_clamp((100.0 - fp) / 100.0, 0.02, 0.98) * mbw);
            gdi_round_rect(hdc, tx - 3, ry + 5, 6, 12, 2, pal->needle, pal->needle, 0);
        } else {
            gdi_round_rect(hdc, mbx, ry + 7, mbw, 8, 4, pal->chart_bg, pal->card_border, 1);
        }
        char pstr[40];
        if (!has_p) snprintf(pstr, sizeof(pstr), "%s", vga_ui(li, U_NA));
        else if (prof == 1) snprintf(pstr, sizeof(pstr), "%.0f%% %s", 100.0 - fp, vga_ui(li, U_MALE_W));
        else if (prof == 2) {
            double nb = 100.0 - fabs(fp - 50.0) * 2.0; if (nb < 0.0) nb = 0.0;
            snprintf(pstr, sizeof(pstr), "%.0f%% %s", nb, vga_ui(li, U_NEUTRAL_W));
        } else snprintf(pstr, sizeof(pstr), "%.0f%% %s", fp, vga_ui(li, U_FEMALE_W));
        uint32_t tc = !has_p ? pal->muted : (fp >= 62.0 ? pal->female : (fp <= 38.0 ? pal->male : pal->purple_txt));
        gdi_draw_rect_w(hdc, mx + lw - 122, ry, 108, 22, pstr, g_fnt_small, tc, DT_RIGHT | DT_VCENTER | DT_SINGLELINE);
    }
    y += ov_h + 12;

    /* 4. Pitch Graphics Row */
    int pt_w = 720, ph_w = mw - pt_w - 14, row4_h = 328;
    draw_pitch_timeline(hdc, mx, y, pt_w, row4_h, &g_res, pal, li);
    draw_pitch_histogram(hdc, mx + pt_w + 14, y, ph_w, row4_h, &g_res, pal, li);
    y += row4_h + 12;

    /* 5. Resonance & Formants Row */
    int vw = (mw - 14) / 2, row5_h = 402;
    draw_vowel_space(hdc, mx, y, vw, row5_h, &g_res, pal, li);
    draw_vtl_ladder(hdc, mx + vw + 14, y, mw - vw - 14, row5_h, &g_res, pal, li);
    y += row5_h + 12;

    /* 6. Summary Acoustic Metrics Strip & Footer */
    paint_report_metrics_strip(hdc, mx, mw, y, pal, li);
    y += 160;
    gdi_draw_rect_w(hdc, mx + 6, y, mw / 2, 22, vga_ui(li, U_RPT_FOOTER), g_fnt_small, pal->muted, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
    gdi_draw_rect_w(hdc, mx + mw / 2, y, mw / 2 - 6, 22, dbadge, g_fnt_small, pal->muted, DT_RIGHT | DT_VCENTER | DT_SINGLELINE);
    g_painting_export = 0;
}

#endif
