#ifndef VGA_I18N_EXT_H
#define VGA_I18N_EXT_H

#include "vga_i18n.h"

/* -------------------------------------------------------------------------
   Unified 16-Language Extended UI Catalog (Desktop + Details + Android JNI)
   Language index [0..15] matches VGA_UI_LANGS in vga_i18n.h:
   0:en, 1:de, 2:es, 3:fr, 4:it, 5:pt, 6:nl, 7:pl,
   8:ru, 9:ja, 10:zh, 11:ko, 12:tr, 13:uk, 14:sv, 15:id
   ------------------------------------------------------------------------- */

#define VGA_DESK_MAX_LANGS 16
#define VGA_EXT_MAX_LANGS  16

typedef enum {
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
    DS_GOAL_SHORT,
    DS_GOAL_TOAST_FMT,
    DS_CURSOR_HZ_FMT,
    DS_HIST_FRAMES_FMT,
    DS_OPEN_F1_FMT,
    DS_VOWEL_F1_FMT,
    DS_VOWEL_F2_FMT,
    DS_NORM_FM_FMT,
    DS_OBS_DIVERGE_FMT,
    DS_OBS_OCTAVE_FMT,
    DS_ENG_NATIVE_FMT,
    DS_FDLG_HOME,
    DS_FDLG_AUDIO_ONLY,
    DS_FDLG_ALL_FILES,
    DS_TAKE_CHIP_FMT,
    DS_TAKES_TITLE,
    DS_TAKE_BASELINE,
    DS_VS_TAKE_FMT,
    DS_TAKE_TOAST_FMT,
    DS_SIG_READY,
    DS_SIG_SILENT,
    DS_SIG_LOW,
    DS_SIG_GOOD,
    DS_SIG_HOT,
    DS_TARGET_BAND_FMT,
    DS_LANG_TITLE,
    DS_LIVE_NOW,
    DS_LIVE_MED,
    DS_COUNT = 61,

    X_DET_KEY_0 = DS_COUNT,
    X_DET_KEY_1,
    X_DET_KEY_2,
    X_DET_KEY_3,
    X_DET_KEY_4,
    X_DET_KEY_5,
    X_DET_KEY_6,
    X_DET_KEY_7,
    X_DET_KEY_8,
    X_DET_KEY_9,
    X_DET_KEY_10,
    X_DET_KEY_11,
    X_DET_KEY_12,
    X_DET_KEY_13,

    X_AND_WELCOME_DESC,
    X_AND_GUIDE_STEP1_SUB,
    X_AND_OFFLINE_PILL,
    X_AND_FORMATS_PILL,
    X_AND_PILLARS_PILL,
    X_AND_SHORT_BRAND,
    X_AND_PLAY,
    X_AND_STOP,
    X_AND_PAUSE,
    X_AND_TAP_PITCH_TIMELINE_HINT,
    X_AND_PAUSED_INSPECT_FMT,
    X_AND_UNREADABLE_URI_ERROR,
    X_AND_MISSING_URI_ERROR,
    X_AND_PLAY_FROM_FMT,
    X_AND_TAP_SEGMENT_HINT,
    X_AND_SAVE,
    X_AND_SHARE,
    X_AND_CANCEL,
    X_AND_SHOW_TIPS,
    X_AND_RESET_DEFAULTS,
    X_AND_RESET_DONE,
    X_AND_EXPORTING,
    X_AND_SAVING,
    X_AND_MIC_LEVEL,
    X_AND_LEFT_SUFFIX,
    X_AND_RECORDING_BADGE,
    X_AND_MIC_QUIET,
    X_AND_MIC_GOOD,
    X_AND_MIC_LOUD,
    X_AND_DISCARDED_TOAST,
    X_AND_METRIC_MEDIAN_PITCH,
    X_AND_METRIC_INTONATION,
    X_AND_METRIC_SPAN,
    X_AND_METRIC_JITTER_FRY,
    X_AND_METRIC_F1_F2,
    X_AND_METRIC_F3_F4,
    X_AND_METRIC_VTL,
    X_AND_METRIC_H1_H2_HNR,
    X_AND_DET_FORMAT,
    X_AND_DET_DURATION,
    X_AND_DET_SIGNAL,
    X_AND_DET_FRAMES,
    X_AND_DET_VOWEL_FRAMES,
    X_AND_MIC_MODE_FILTER,
    X_AND_MIC_MODE_RAW,
    X_AND_MIC_MODE_HINT_FILTER,
    X_AND_MIC_MODE_HINT_RAW,
    X_AND_BOOST_HINT,
    X_AND_ON_WORD,
    X_AND_OFF_WORD,
    X_AND_ACTIVE_DRILL_TITLE,
    X_AND_TAP_CHART_HINT,
    X_AND_OPEN_F1_FMT,
    X_AND_VOWEL_F1_TIP_FMT,
    X_AND_VOWEL_F2_TIP_FMT,
    X_AND_HIST_FRAMES_FMT,
    X_AND_RECORDING_NOTICE,
    X_AND_MODE_SWITCHED_TOAST,
    X_AND_BOOST_STATUS,
    X_AND_LIVE_PITCH_LABEL,
    X_AND_LIVE_VTL_LABEL,
    X_AND_ONBOARDING_TITLE,
    X_AND_ONBOARDING_SUBTITLE,
    X_AND_IDENTITY_FEMALE_SHORT,
    X_AND_IDENTITY_FEMALE_DESC,
    X_AND_IDENTITY_MALE_SHORT,
    X_AND_IDENTITY_MALE_DESC,
    X_AND_IDENTITY_NONBINARY_SHORT,
    X_AND_IDENTITY_NONBINARY_DESC,
    X_AND_VOICE_GOAL_LABEL,
    X_AND_VOICE_IDENTITY_TITLE,
    X_AND_NOISE_FILTER_LABEL,
    X_AND_NOISE_REDUCED_BADGE,
    X_AND_TAKE_PILL_FMT,
    X_AND_BASELINE_TAKE_BADGE,
    X_AND_VS_PREV_TAKE_FMT,
    X_AND_ARCHIVED_TAKE_HINT,
    X_AND_LATEST_TAKE_BTN,
    X_AND_LIVE_TARGET_BAND_FMT,
    X_AND_LIVE_IN_TARGET_BADGE,
    X_AND_MED_SHORT,
    X_AND_ERR_MIC_INIT,
    X_AND_ERR_MIC_START,
    X_AND_ERR_MIC_READ_FMT,
    X_AND_ERR_NO_PICKER,
    X_AND_ERR_DECODE_SHORT,
    X_EXT_COUNT
} VgaExtStrKey;

#define X_AND_FIRST_KEY X_AND_WELCOME_DESC
#define X_AND_KEY_COUNT (X_EXT_COUNT - X_AND_FIRST_KEY)

static const char *const VGA_EXT_STRS[X_EXT_COUNT][VGA_EXT_MAX_LANGS] = {
    [DS_ACTIVE_DRILL] = {
        "Practice Drill", "Aktive Übung", "Ejercicio práctico", "Exercice actif",
        "Esercizio attivo", "Exercício ativo", "Actieve oefening", "Ćwiczenie",
        "Упражнение", "練習ドリル", "当前训练项目", "실습 훈련",
        "Aktif Egzersiz", "Активна вправа", "Aktiv övning", "Latihan Praktik"
    },
    [DS_LIVE_PITCH] = {
        "Live Pitch", "Live-Tonhöhe", "Tono en vivo", "Hauteur live",
        "Tono live", "Tom ao vivo", "Live toonhoogte", "Ton na żywo",
        "Тон онлайн", "ライブ音高", "实时音高", "실시간 음높이",
        "Canlı Perde", "Тон наживо", "Realtidston", "Nada Langsung"
    },
    [DS_LIVE_RES] = {
        "Live Resonance", "Live-Resonanz", "Resonancia en vivo", "Résonance live",
        "Risonanza live", "Ressonância live", "Live resonantie", "Rezonans",
        "Резонанс", "ライブ共鳴", "实时共鸣", "실시간 공명",
        "Canlı Rezonans", "Резонанс наживо", "Realtidsresonans", "Resonansi Langsung"
    },
    [DS_RESET_DEF] = {
        "Reset Settings to Defaults", "Standardeinstellungen wiederherstellen", "Restablecer ajustes", "Réinitialiser les paramètres",
        "Ripristina predefiniti", "Restaurar padrões", "Standaardwaarden herstellen", "Przywróć domyślne",
        "Сбросить настройки", "初期設定に戻す", "恢复默认设置", "기본 설정으로 초기화",
        "Varsayılan Ayarlara Sıfırla", "Скинути налаштування", "Återställ standardinställningar", "Kembalikan Pengaturan Awal"
    },
    [DS_RESET_TOAST] = {
        "Settings reset to defaults", "Einstellungen zurückgesetzt", "Ajustes restablecidos", "Paramètres réinitialisés",
        "Impostazioni ripristinate", "Configurações restauradas", "Instellingen hersteld", "Przywrócono domyślne",
        "Настройки сброшены", "設定をリセットしました", "已恢复默认设置", "설정이 기본값으로 초기화되었습니다",
        "Ayarlar varsayılana sıfırlandı", "Налаштування скинуто", "Inställningar återställda", "Pengaturan dikembalikan ke awal"
    },
    [DS_CANCEL] = {
        "Cancel", "Abbrechen", "Cancelar", "Annuler",
        "Annulla", "Cancelar", "Annuleren", "Anuluj",
        "Отмена", "キャンセル", "取消", "취소",
        "İptal", "Скасувати", "Avbryt", "Batal"
    },
    [DS_BOOST_ON] = {
        "WAV Boost: ON", "WAV-Boost: EIN", "Boost WAV: SÍ", "Boost WAV : OUI",
        "Boost WAV: SÌ", "Boost WAV: SIM", "WAV-boost: AAN", "Boost WAV: WŁ.",
        "Усил. WAV: ВКЛ", "WAV増幅: ON", "音量增强: 开", "WAV 증폭: 켜짐",
        "WAV Güçlendirme: AÇIK", "Підсил. WAV: УВІМК", "WAV-förstärk: PÅ", "Penguat WAV: AKTIF"
    },
    [DS_BOOST_OFF] = {
        "WAV Boost: OFF", "WAV-Boost: AUS", "Boost WAV: NO", "Boost WAV : NON",
        "Boost WAV: NO", "Boost WAV: NÃO", "WAV-boost: UIT", "Boost WAV: WYŁ.",
        "Усил. WAV: ВЫКЛ", "WAV増幅: OFF", "音量增强: 关", "WAV 증폭: 꺼짐",
        "WAV Güçlendirme: KAPALI", "Підсил. WAV: ВИМК", "WAV-förstärk: AV", "Penguat WAV: NONAKTIF"
    },
    [DS_MODE_TOAST] = {
        "Explanation style", "Erklärungsstil", "Estilo de explicación", "Style d'explication",
        "Stile spiegazione", "Estilo de explicação", "Uitlegstijl", "Styl wyjaśnień",
        "Режим отчёта", "表示スタイル", "解说模式", "설명 스타일",
        "Açıklama stili", "Стиль пояснень", "Förklaringsstil", "Gaya penjelasan"
    },
    [DS_TRUST_OFFLINE] = {
        "100% Offline", "100 % Offline", "100 % Sin conexión", "100 % Hors ligne",
        "100% Offline", "100% Offline", "100% Offline", "100% Offline",
        "100% Офлайн", "100% オフライン", "100% 本地离线", "100% 오프라인",
        "%100 Çevrimdışı", "100% Офлайн", "100 % Offline", "100% Luring"
    },
    [DS_TRUST_FORMATS] = {
        "WAV · MP3 · FLAC · OGG", "WAV · MP3 · FLAC · OGG", "WAV · MP3 · FLAC · OGG", "WAV · MP3 · FLAC · OGG",
        "WAV · MP3 · FLAC · OGG", "WAV · MP3 · FLAC · OGG", "WAV · MP3 · FLAC · OGG", "WAV · MP3 · FLAC · OGG",
        "WAV · MP3 · FLAC · OGG", "WAV · MP3 · FLAC · OGG", "WAV · MP3 · FLAC · OGG", "WAV · MP3 · FLAC · OGG",
        "WAV · MP3 · FLAC · OGG", "WAV · MP3 · FLAC · OGG", "WAV · MP3 · FLAC · OGG", "WAV · MP3 · FLAC · OGG"
    },
    [DS_TRUST_PILLARS] = {
        "5 Voice Pillars", "5 Stimm-Säulen", "5 Pilares Vocales", "5 Piliers Vocaux",
        "5 Pilastri Vocali", "5 Pilares Vocais", "5 Stempijlers", "5 Filarów Głosu",
        "5 параметров", "5つの音響指標", "5项核心声学指标", "5가지 음성 지표",
        "5 Akustik Sütun", "5 параметрів голосу", "5 röstpelare", "5 Pilar Akustik"
    },
    [DS_WARN_CLIP] = {
        "Clipping detected", "Übersteuerung erkannt", "Saturación detectada", "Écrêtage détecté",
        "Clipping rilevato", "Ceifamento detectado", "Clipping gedetecteerd", "Wykryto przesterowanie",
        "Обнаружен клиппинг", "音割れを検出", "检测到削波失真", "클리핑(음 깨짐) 감지됨",
        "Seste kırpılma algılandı", "Виявлено кліпінг", "Överstyrning upptäckt", "Terdeteksi distorsi kliping"
    },
    [DS_WARN_SNR] = {
        "High background noise", "Hohes Hintergrundrauschen", "Ruido de fondo alto", "Bruit de fond élevé",
        "Rumore di fondo alto", "Ruído de fondo alto", "Veel achtergrondlawaai", "Wysoki szum tła",
        "Высокий шум фона", "背景ノイズが高い", "背景噪音较高", "배경 소음이 높음",
        "Yüksek arka plan gürültüsü", "Високий фоновий шум", "Högt bakgrundsbrus", "Kebisingan latar tinggi"
    },
    [DS_WARN_SHORT] = {
        "Short speech sample", "Kurze Sprachprobe", "Muestra de voz corta", "Échantillon vocal court",
        "Campione vocale breve", "Amostra de fala curta", "Kort spraakfragment", "Krótka próbka mowy",
        "Короткий фрагмент речи", "音声サンプルが短い", "语音片段较短", "짧은 음성 샘플",
        "Kısa konuşma örneği", "Короткий фрагмент мовлення", "Kort röstprov", "Sampel suara pendek"
    },
    [DS_WARN_BW] = {
        "Limited bandwidth (narrowband)", "Begrenzte Bandbreite (Schmalband)", "Ancho de banda limitado", "Bande passante limitée",
        "Banda limitata", "Largura de banda limitada", "Beperkte bandbreedte", "Ograniczone pasmo",
        "Узкая полоса частот", "帯域幅が狭い", "频带受限（窄带音频）", "제한된 대역폭 (협대역)",
        "Sınırlı bant genişliği (dar bant)", "Обмежена смуга частот", "Begränsad bandbredd (smalband)", "Lebar pita terbatas (narrowband)"
    },
    [DS_OPEN] = {
        "Open", "Öffnen", "Abrir", "Ouvrir",
        "Apri", "Abrir", "Openen", "Otwórz",
        "Открыть", "開く", "打开", "열기",
        "Aç", "Відкрити", "Öppna", "Buka"
    },
    [DS_SAVE] = {
        "Save", "Speichern", "Guardar", "Enregistrer",
        "Salva", "Guardar", "Opslaan", "Zapisz",
        "Сохранить", "保存", "保存", "저장",
        "Kaydet", "Зберегти", "Spara", "Simpan"
    },
    [DS_ONB_TITLE] = {
        "Choose Your Identity & Voice Goal", "Identität & Stimmziel wählen", "Elige tu identidad y objetivo vocal", "Choisissez votre identité et objectif vocal",
        "Scegli la tua identità e obiettivo vocale", "Escolha sua identidade e objetivo vocal", "Kies je identiteit en stemdoel", "Wybierz tożsamość i cel głosowy",
        "Выберите идентичность и цель голоса", "アイデンティティと声の目標を選択", "选择您的声音身份与训练目标", "음성 정체성 및 목표 선택",
        "Kimliğinizi ve Ses Hedefinizi Seçin", "Оберіть ідентичність та ціль голосу", "Välj din identitet och ditt röstmål", "Pilih Identitas & Target Suara Anda"
    },
    [DS_ONB_SUB] = {
        "Stored privately on this device to tailor coaching targets and practice drills. Change anytime.", "Lokal auf diesem Gerät gespeichert, um Coaching-Ziele und Übungen anzupassen. Jederzeit änderbar.", "Se guarda localmente para personalizar objetivos de entrenamiento y ejercicios. Cambiable en cualquier momento.", "Enregistré localement pour adapter les objectifs de coaching et les exercices. Modifiable à tout moment.",
        "Salvato localmente per personalizzare obiettivi e esercizi di coaching. Modificabile in qualsiasi momento.", "Salvo localmente para personalizar metas e exercícios de treinamento. Alterável a qualquer momento.", "Lokaal opgeslagen om coachingdoelen en oefeningen op maat te maken. Altijd aanpasbaar.", "Przechowywane lokalnie, aby dopasować cele treningowe i ćwiczenia. Można zmienić w dowolnym momencie.",
        "Хранится локально для настройки целей и упражнений. Можно изменить в любое время.", "コーチング目標と練習ドリルを調整するため端末内にのみ保存されます。いつでも変更できます。", "仅保存在本机本地，用于定制训练目标与发音练习，可随时更改。", "코칭 목표와 연습 과정을 맞춤 설정하기 위해 기기에만 비공개로 저장됩니다. 언제든 변경 가능합니다.",
        "Antrenman hedeflerini ve egzersizleri uyarlamak için yalnızca bu cihazda saklanır. İstediğiniz zaman değiştirebilirsiniz.", "Зберігається локально на цьому пристрої для налаштування цілей і вправ. Можна змінити будь-коли.", "Lagras privat på den här enheten för att anpassa träningsmål och övningar. Kan ändras när som helst.", "Disimpan secara pribadi di perangkat ini untuk menyesuaikan target latihan. Dapat diubah kapan saja."
    },
    [DS_ONB_FEMALE] = {
        "Female", "Weiblich", "Femenino", "Féminin",
        "Femminile", "Feminino", "Vrouwelijk", "Kobieta",
        "Женский", "女性", "女性", "여성",
        "Kadın", "Жіночий", "Kvinnlig", "Perempuan"
    },
    [DS_ONB_FEMALE_DESC] = {
        "Brighter resonance, lifted F1/F2 vowel brightness, and higher conversational pitch range", "Hellere Resonanz, angehobene Vokal-Brillanz (F1/F2) und höhere Sprechstimmlage", "Resonancia más brillante, mayor brillo vocálico F1/F2 y rango tonal conversacional alto", "Résonance plus claire, brillance vocalique F1/F2 accrue et registre conversationnel haut",
        "Risonanza più brillante, chiarezza vocalica F1/F2 e registro conversazionale acuto", "Ressonância mais brilhante, clareza vocálica F1/F2 e faixa tonal conversacional alta", "Heldere resonantie, verlichte F1/F2-klinkerhelderheid en hoger spreekbereik", "Jaśniejszy rezonans, podniesiona barwa F1/F2 i wyższy rejestr konwersacyjny",
        "Более светлый резонанс, высокая яркость гласных F1/F2 и высокий речевой диапазон", "明るい共鳴、高めのF1/F2母音の響き、および高めの会話ピッチ域を目標にします", "更明亮的口腔共鸣、提升的 F1/F2 元音明亮度与较高的日常对话音高范围", "더 밝은 공명, 향상된 F1/F2 모음 밝기 및 높은 일상 대화 음높이 대역",
        "Daha parlak rezonans, yükseltilmiş F1/F2 ünlü parlaklığı ve daha tiz konuşma aralığı", "Світліший резонанс, вища яскравість голосних F1/F2 та високий розмовний діапазон", "Ljusare resonans, lyft F1/F2-vokalklang och högre samtalsregister", "Resonansi lebih cerah, kecerahan vokal F1/F2 lebih tinggi, dan rentang nada bicara tinggi"
    },
    [DS_ONB_MALE] = {
        "Male", "Männlich", "Masculino", "Masculin",
        "Maschile", "Masculino", "Mannelijk", "Mężczyzna",
        "Мужской", "男性", "男性", "남성",
        "Erkek", "Чоловічий", "Manlig", "Laki-laki"
    },
    [DS_ONB_MALE_DESC] = {
        "Warmer chest-grounded resonance, fuller lower formants, and grounded low pitch register", "Wärmere Brustresonanz, tiefere Formanten und ruhigere tiefe Sprechstimmlage", "Resonancia más cálida de pecho, formantes más graves y registro tonal bajo", "Résonance thoracique plus chaude, formants plus graves et registre vocal grave",
        "Risonanza di petto più calda, formanti più profondi e registro grave stabile", "Ressonância peitoral mais encorpada, formantes graves e registro vocal baixo", "Warmere borstresonantie, lagere formanten en stabiel laag stemregister", "Cieplejszy rezonans piersiowy, niższe formanty i spokojniejszy niski rejestr",
        "Более тёплый грудной резонанс, низкие форманты и глубокий речевой регистр", "温かみのある胸声共鳴、低めのフォルマント、落ち着いた低音域を目標にします", "更温暖浑厚的胸腔共鸣、更饱满的低频共振峰与沉稳的低音说话声区", "따뜻한 흉성 기반 공명, 풍부한 저주파 포먼트 및 안정적인 저음역대",
        "Daha sıcak göğüs rezonansı, dolgun alt formantlar ve dengeli pes konuşma aralığı", "Тепліший грудний резонанс, глибші нижні форманти та стабільний низький регістр", "Varmare bröstresonans, fylligare lägre formanter och stabilt lågt röstläge", "Resonansi dada lebih hangat, forman rendah lebih penuh, dan register nada rendah stabil"
    },
    [DS_ONB_NB] = {
        "Nonbinary", "Non-binär", "No binario", "Non-binaire",
        "Non binario", "Não binário", "Non-binair", "Niebinarna",
        "Небинарный", "ノンバイナリー", "非二元", "논바이너리",
        "Non-binary", "Небінарний", "Icke-binär", "Nonbiner"
    },
    [DS_ONB_NB_DESC] = {
        "Balanced neutral resonance and flexible center/overlap conversational pitch register", "Ausgewogene neutrale Resonanz und flexibler mittlerer Stimmbereich", "Resonancia neutra equilibrada y registro conversacional central flexible", "Résonance neutre équilibrée et registre vocal central flexible",
        "Risonanza neutra bilanciata e registro conversazionale centrale flessibile", "Ressonância neutra equilibrada e registro vocal central flexível", "Gebalanceerde neutrale resonantie en flexibel midden-stemregister", "Zrównoważony neutralny rezonans i elastyczny rejestr środkowy",
        "Сбалансированный нейтральный резонанс и гибкий средний диапазон", "バランスの取れた中性的共鳴と柔軟な中間ピッチ域を目標にします", "均衡中性的共鸣色彩与灵活自然的中性重叠对话音高区", "균형 잡힌 중성적 공명과 유연한 중간 중첩 대화 음역대",
        "Dengeli nötr rezonans ve esnek merkez konuşma perdesi aralığı", "Збалансований нейтральний резонанс і гнучкий середній розмовний регістр", "Balanserad neutral resonans och flexibelt mellersta samtalsregister", "Resonansi netral seimbang dan register nada bicara tengah yang fleksibel"
    },
    [DS_GOAL_LBL] = {
        "Voice Goal", "Stimmziel", "Objetivo vocal", "Objectif vocal",
        "Obiettivo vocale", "Objetivo vocal", "Stemdoel", "Cel głosowy",
        "Цель голоса", "音声目標", "声音目标", "음성 목표",
        "Ses Hedefi", "Ціль голосу", "Röstmål", "Target Suara"
    },
    [DS_SET_IDENTITY] = {
        "Voice Identity / Goal", "Stimm-Identität / Ziel", "Identidad / Objetivo vocal", "Identité / Objectif vocal",
        "Identità / Obiettivo vocale", "Identidade / Objetivo vocal", "Stemidentiteit / Doel", "Tożsamość / Cel głosowy",
        "Идентичность / Цель", "声のアイデンティティ / 目標", "声音身份 / 目标", "음성 정체성 / 목표",
        "Ses Kimliği / Hedefi", "Ідентичність / Ціль", "Röstidentitet / Mål", "Identitas / Target Suara"
    },
    [DS_NOISE_FILTER_ON] = {
        "Noise Filter", "Rauschfilter", "Filtro de ruido", "Filtre anti-bruit",
        "Filtro antirumore", "Filtro de ruído", "Ruisfilter", "Filtr szumu",
        "Фильтр шума", "ノイズフィルター", "降噪滤波", "노이즈 필터",
        "Gürültü Filtresi", "Фільтр шуму", "Brusfilter", "Filter Kebisingan"
    },
    [DS_CLICK_TIMELINE_HINT] = {
        "Click or drag timeline to play from there", "Klicken/Ziehen in der Zeitleiste startet Wiedergabe dort", "Haz clic o arrastra en la línea para reproducir desde ahí", "Cliquez ou glissez sur la courbe pour écouter à cet endroit",
        "Clicca o trascina sulla timeline per ascoltare da quel punto", "Clique ou arraste na linha para ouvir a partir dali", "Klik of sleep op de tijdlijn om vanaf daar af te spelen", "Kliknij lub przeciągnij na osi czasu, aby odtworzyć od tego miejsca",
        "Нажмите или потяните по графику для воспроизведения с этой точки", "タイムラインをクリック／ドラッグするとその位置から再生します", "点击或拖动时间轴即可从该位置播放", "타임라인을 클릭하거나 드래그하여 해당 지점부터 재생",
        "O noktadan oynatmak için zaman çizgisine tıklayın veya sürükleyin", "Натисніть або потягніть шкалу часу для відтворення з цієї точки", "Klicka eller dra på tidslinjen för att spela därifrån", "Klik atau seret lini masa untuk memutar dari titik tersebut"
    },
    [DS_PLAY_FROM_FMT] = {
        "Click to play from %.2fs", "Klicken: Wiedergabe ab %.2fs", "Clic para reproducir desde %.2fs", "Cliquer pour lire dès %.2fs",
        "Clic per riprodurre da %.2fs", "Clique para ouvir de %.2fs", "Klik om af te spelen vanaf %.2fs", "Kliknij, aby odtworzyć od %.2fs",
        "Нажмите для воспр. с %.2fс", "クリックして %.2f秒 から再生", "点击从 %.2f秒 处播放", "클릭하여 %.2f초부터 재생",
        "%.2f sn'den oynatmak için tıklayın", "Натисніть для відтв. з %.2fс", "Klicka för uppspelning från %.2fs", "Klik untuk putar dari %.2fd"
    },
    [DS_PAUSE_BTN] = {
        "Pause", "Pause", "Pausa", "Pause",
        "Pausa", "Pausa", "Pauze", "Pauza",
        "Пауза", "一時停止", "暂停", "일시정지",
        "Duraklat", "Пауза", "Pausa", "Jeda"
    },
    [DS_PLAY_BTN] = {
        "Play", "Abspielen", "Reproducir", "Lire",
        "Riproduci", "Ouvir", "Afspelen", "Odtwórz",
        "Воспр.", "再生", "播放", "재생",
        "Oynat", "Відтв.", "Spela", "Putar"
    },
    [DS_GOAL_SHORT] = {
        "Goal", "Ziel", "Meta", "Objectif",
        "Obiettivo", "Meta", "Doel", "Cel",
        "Цель", "目標", "目标", "목표",
        "Hedef", "Ціль", "Mål", "Target"
    },
    [DS_GOAL_TOAST_FMT] = {
        "Voice Goal: %s", "Stimmziel: %s", "Objetivo vocal: %s", "Objectif vocal : %s",
        "Obiettivo vocale: %s", "Objetivo vocal: %s", "Stemdoel: %s", "Cel głosowy: %s",
        "Цель голоса: %s", "音声目標: %s", "声音目标: %s", "음성 목표: %s",
        "Ses Hedefi: %s", "Ціль голосу: %s", "Röstmål: %s", "Target Suara: %s"
    },
    [DS_CURSOR_HZ_FMT] = {
        "t = %.2fs  ·  Cursor %.0f Hz (%s)", "t = %.2fs  ·  Cursor %.0f Hz (%s)", "t = %.2fs  ·  Cursor %.0f Hz (%s)", "t = %.2fs  ·  Curseur %.0f Hz (%s)",
        "t = %.2fs  ·  Cursore %.0f Hz (%s)", "t = %.2fs  ·  Cursor %.0f Hz (%s)", "t = %.2fs  ·  Cursor %.0f Hz (%s)", "t = %.2fs  ·  Kursor %.0f Hz (%s)",
        "t = %.2fс  ·  Курсор %.0f Гц (%s)", "t = %.2f秒  ·  カーソル %.0f Hz (%s)", "t = %.2f秒  ·  光标 %.0f Hz (%s)", "t = %.2f초  ·  커서 %.0f Hz (%s)",
        "t = %.2fs  ·  İmleç %.0f Hz (%s)", "t = %.2fс  ·  Курсор %.0f Гц (%s)", "t = %.2fs  ·  Markör %.0f Hz (%s)", "t = %.2fd  ·  Kursor %.0f Hz (%s)"
    },
    [DS_HIST_FRAMES_FMT] = {
        "Frames: %d (%.1f%%)", "Abschnitte: %d (%.1f%%)", "Tramas: %d (%.1f%%)", "Trames : %d (%.1f%%)",
        "Frame: %d (%.1f%%)", "Quadros: %d (%.1f%%)", "Frames: %d (%.1f%%)", "Ramki: %d (%.1f%%)",
        "Кадры: %d (%.1f%%)", "フレーム数: %d (%.1f%%)", "帧数: %d (%.1f%%)", "프레임: %d (%.1f%%)",
        "Kareler: %d (%.1f%%)", "Кадри: %d (%.1f%%)", "Ramar: %d (%.1f%%)", "Bingkai: %d (%.1f%%)"
    },
    [DS_OPEN_F1_FMT] = {
        "Open F1: %.0f Hz", "Offenes F1: %.0f Hz", "F1 abierta: %.0f Hz", "F1 ouverte : %.0f Hz",
        "F1 aperta: %.0f Hz", "F1 aberta: %.0f Hz", "Open F1: %.0f Hz", "Otwarte F1: %.0f Hz",
        "Откр. F1: %.0f Гц", "開母音 F1: %.0f Hz", "开元音 F1: %.0f Hz", "개모음 F1: %.0f Hz",
        "Açık F1: %.0f Hz", "Відкр. F1: %.0f Гц", "Öppen F1: %.0f Hz", "F1 Terbuka: %.0f Hz"
    },
    [DS_VOWEL_F1_FMT] = {
        "F1 (Openness): %.0f Hz", "F1 (Öffnung): %.0f Hz", "F1 (Apertura): %.0f Hz", "F1 (Ouverture) : %.0f Hz",
        "F1 (Apertura): %.0f Hz", "F1 (Abertura): %.0f Hz", "F1 (Opening): %.0f Hz", "F1 (Otwarcie): %.0f Hz",
        "F1 (Открытость): %.0f Гц", "F1 (口の開き): %.0f Hz", "F1 (开口度): %.0f Hz", "F1 (개구도): %.0f Hz",
        "F1 (Açıklık): %.0f Hz", "F1 (Відкритість): %.0f Гц", "F1 (Öppenhet): %.0f Hz", "F1 (Bukaan): %.0f Hz"
    },
    [DS_VOWEL_F2_FMT] = {
        "F2 (Brightness): %.0f Hz", "F2 (Brillanz): %.0f Hz", "F2 (Brillo): %.0f Hz", "F2 (Brillance) : %.0f Hz",
        "F2 (Brillantezza): %.0f Hz", "F2 (Brilho): %.0f Hz", "F2 (Helderheid): %.0f Hz", "F2 (Jasność): %.0f Hz",
        "F2 (Яркость): %.0f Гц", "F2 (母音の明るさ): %.0f Hz", "F2 (明亮度): %.0f Hz", "F2 (밝기): %.0f Hz",
        "F2 (Parlaklık): %.0f Hz", "F2 (Яскравість): %.0f Гц", "F2 (Ljushet): %.0f Hz", "F2 (Kecerahan): %.0f Hz"
    },
    [DS_NORM_FM_FMT] = {
        "Female ~%.0f Hz  ·  Male ~%.0f Hz", "Weiblich ~%.0f Hz  ·  Männlich ~%.0f Hz", "Femenino ~%.0f Hz  ·  Masculino ~%.0f Hz", "Féminin ~%.0f Hz  ·  Masculin ~%.0f Hz",
        "Femminile ~%.0f Hz  ·  Maschile ~%.0f Hz", "Feminino ~%.0f Hz  ·  Masculino ~%.0f Hz", "Vrouwelijk ~%.0f Hz  ·  Mannelijk ~%.0f Hz", "Kobieta ~%.0f Hz  ·  Mężczyzna ~%.0f Hz",
        "Жен. ~%.0f Гц  ·  Муж. ~%.0f Гц", "女性目安 ~%.0f Hz  ·  男性目安 ~%.0f Hz", "女性 ~%.0f Hz  ·  男性 ~%.0f Hz", "여성 ~%.0f Hz  ·  남성 ~%.0f Hz",
        "Kadın ~%.0f Hz  ·  Erkek ~%.0f Hz", "Жін. ~%.0f Гц  ·  Чол. ~%.0f Гц", "Kvinnlig ~%.0f Hz  ·  Manlig ~%.0f Hz", "Perempuan ~%.0f Hz  ·  Laki-laki ~%.0f Hz"
    },
    [DS_OBS_DIVERGE_FMT] = {
        "Pitch (%.0f%% F) vs. Resonance (%.0f%% F) diverge.", "Abweichung: Tonhöhe %.0f%% W vs. Resonanz %.0f%% W.", "Divergencia entre tono (%.0f%% F) y resonancia (%.0f%% F).", "Écart entre hauteur (%.0f%% F) et résonance (%.0f%% F).",
        "Divergenza tra tono (%.0f%% F) e risonanza (%.0f%% F).", "Divergência entre tom (%.0f%% F) e ressonância (%.0f%% F).", "Verschil tussen toonhoogte (%.0f%% V) en resonantie (%.0f%% V).", "Rozbieżność: ton (%.0f%% K) vs. rezonans (%.0f%% K).",
        "Расхождение: тон (%.0f%% Ж) и резонанс (%.0f%% Ж).", "音高 (%.0f%% 女) と共鳴 (%.0f%% 女) に乖離があります。", "音高 (%.0f%% 女) 与共鸣 (%.0f%% 女) 倾向存在差异。", "음높이(%.0f%% 여)와 공명(%.0f%% 여) 경향이 서로 다릅니다.",
        "Perde (%%%.0f K) ile Rezonans (%%%.0f K) farklılaşıyor.", "Розбіжність між тоном (%.0f%% Ж) та резонансом (%.0f%% Ж).", "Tonhöjd (%.0f%% K) och resonans (%.0f%% K) skiljer sig åt.", "Nada (%.0f%% W) dan Resonansi (%.0f%% W) berbeda arah."
    },
    [DS_OBS_OCTAVE_FMT] = {
        "Octave-doubling guard corrected %d frame(s).", "Oktav-Schutz: %d Abschnitt(e) korrigiert.", "Protección de octava corrigió %d trama(s).", "Protection d'octave : %d trame(s) corrigée(s).",
        "Protezione ottava: %d frame corretti.", "Proteção de oitava corrigiu %d quadro(s).", "Octaafbeveiliging corrigeerde %d frame(s).", "Ochrona oktawowa skorygowała %d ramek.",
        "Защита от скачков октавы исправила кадров: %d.", "オクターブ誤検出ガードが %d フレームを補正しました。", "倍频程防跳变保护已修正 %d 帧。", "옥타브 배음 보정기가 %d개 프레임을 보정했습니다.",
        "Oktav sıçrama koruması %d kareyi düzeltti.", "Захист від стрибків октави виправив кадрів: %d.", "Oktavskyddet korrigerade %d ram(ar).", "Pelindung lompatan oktaf mengoreksi %d bingkai."
    },
    [DS_ENG_NATIVE_FMT] = {
        "Native Compiled C (Standalone)  (%.1f ms)", "Nativer C-Kern (Standalone)  (%.1f ms)", "Motor C nativo (Autónomo)  (%.1f ms)", "Moteur C natif (Autonome)  (%.1f ms)",
        "Motore C nativo (Standalone)  (%.1f ms)", "Motor C nativo (Autônomo)  (%.1f ms)", "Native C-engine (Standalone)  (%.1f ms)", "Natywny silnik C (Standalone)  (%.1f ms)",
        "Нативный движок C (Автономный)  (%.1f мс)", "ネイティブ C エンジン (スタンドアロン)  (%.1f ms)", "原生编译 C 引擎 (独立运行)  (%.1f ms)", "네이티브 컴파일 C 엔진 (독립 실행)  (%.1f ms)",
        "Yerel Derlenmiş C Motoru (Bağımsız)  (%.1f ms)", "Нативний рушій C (Автономний)  (%.1f мс)", "Nativ C-motor (Fristående)  (%.1f ms)", "Mesin C Native (Mandiri)  (%.1f ms)"
    },
    [DS_FDLG_HOME] = {
        "Home", "Persönlich", "Inicio", "Dossier",
        "Cartella Home", "Início", "Persoonlijk", "Domowy",
        "Домой", "ホーム", "主目录", "홈",
        "Başlangıç", "Домівка", "Hem", "Beranda"
    },
    [DS_FDLG_AUDIO_ONLY] = {
        "Audio Only", "Nur Audio", "Solo audio", "Audio seul",
        "Solo audio", "Só áudio", "Alleen audio", "Tylko audio",
        "Только аудио", "音声のみ", "仅音频", "오디오만",
        "Yalnızca Ses", "Лише аудіо", "Endast ljud", "Hanya Audio"
    },
    [DS_FDLG_ALL_FILES] = {
        "All Files", "Alle Dateien", "Todos", "Tous",
        "Tutti i file", "Todos", "Alle bestanden", "Wszystkie",
        "Все файлы", "すべて", "全部文件", "모든 파일",
        "Tüm Dosyalar", "Усі файли", "Alla filer", "Semua Berkas"
    },
    [DS_TAKE_CHIP_FMT] = {
        "Take %d/%d", "Aufn. %d/%d", "Toma %d/%d", "Prise %d/%d",
        "Prova %d/%d", "Tomada %d/%d", "Opname %d/%d", "Ujęcie %d/%d",
        "Дубль %d/%d", "テイク %d/%d", "录音 %d/%d", "테이크 %d/%d",
        "Kayıt %d/%d", "Дубль %d/%d", "Tagning %d/%d", "Rekaman %d/%d"
    },
    [DS_TAKES_TITLE] = {
        "Session Takes  ·  [ / ]", "Sitzungs-Aufnahmen  ·  [ / ]", "Tomas de la sesión  ·  [ / ]", "Prises de la session  ·  [ / ]",
        "Prove della sessione  ·  [ / ]", "Tomadas da sessão  ·  [ / ]", "Sessie-opnames  ·  [ / ]", "Ujęcia w sesji  ·  [ / ]",
        "Дубли сессии  ·  [ / ]", "セッション録音履歴  ·  [ / ]", "会话录音对比  ·  [ / ]", "세션 테이크 비교  ·  [ / ]",
        "Oturum Kayıtları  ·  [ / ]", "Дублі сесії  ·  [ / ]", "Sessionstagningar  ·  [ / ]", "Rekaman Sesi  ·  [ / ]"
    },
    [DS_TAKE_BASELINE] = {
        "Baseline (#1)", "Basis (#1)", "Base (#1)", "Référence (#1)",
        "Base (#1)", "Base (#1)", "Basis (#1)", "Baza (#1)",
        "База (№1)", "基準 (#1)", "基准 (#1)", "기준 (#1)",
        "Temel (#1)", "База (№1)", "Baslinje (#1)", "Dasar (#1)"
    },
    [DS_VS_TAKE_FMT] = {
        "vs #%d", "ggü. #%d", "vs #%d", "vs #%d",
        "vs #%d", "vs #%d", "t.o.v. #%d", "wzgl. #%d",
        "к №%d", "#%d比", "对比#%d", "#%d 대비",
        "#%d'e göre", "до №%d", "mot #%d", "vs #%d"
    },
    [DS_TAKE_TOAST_FMT] = {
        "Take %d/%d: %s", "Aufnahme %d/%d: %s", "Toma %d/%d: %s", "Prise %d/%d : %s",
        "Prova %d/%d: %s", "Tomada %d/%d: %s", "Opname %d/%d: %s", "Ujęcie %d/%d: %s",
        "Дубль %d/%d: %s", "テイク %d/%d: %s", "录音 %d/%d: %s", "테이크 %d/%d: %s",
        "Kayıt %d/%d: %s", "Дубль %d/%d: %s", "Tagning %d/%d: %s", "Rekaman %d/%d: %s"
    },
    [DS_SIG_READY] = {
        "Mic: Ready", "Mikro: Bereit", "Mic: Listo", "Micro : Prêt",
        "Mic: Pronto", "Mic: Pronto", "Mic: Gereed", "Mikr.: Gotowy",
        "Микрофон: Готов", "マイク: 待機中", "麦克风: 就绪", "마이크: 준비됨",
        "Mikrofon: Hazır", "Мікрофон: Готовий", "Mik: Redo", "Mik: Siap"
    },
    [DS_SIG_SILENT] = {
        "Mic: Silent", "Mikro: Stille", "Mic: Silencio", "Micro : Silence",
        "Mic: Silenzio", "Mic: Silêncio", "Mic: Stil", "Mikr.: Cisza",
        "Микрофон: Тишина", "マイク: 無音", "麦克风: 静音", "마이크: 무음",
        "Mikrofon: Sessiz", "Мікрофон: Тиша", "Mik: Tyst", "Mik: Hening"
    },
    [DS_SIG_LOW] = {
        "Mic: Quiet", "Mikro: Leise", "Mic: Bajo", "Micro : Faible",
        "Mic: Basso", "Mic: Baixo", "Mic: Zacht", "Mikr.: Cicho",
        "Микрофон: Тихо", "マイク: 小音量", "麦克风: 偏弱", "마이크: 작음",
        "Mikrofon: Düşük", "Мікрофон: Тихо", "Mik: Låg", "Mik: Pelan"
    },
    [DS_SIG_GOOD] = {
        "Mic: Optimal", "Mikro: Optimal", "Mic: Óptimo", "Micro : Optimal",
        "Mic: Ottimale", "Mic: Ideal", "Mic: Optimaal", "Mikr.: Optymalny",
        "Микрофон: Норма", "マイク: 良好", "麦克风: 良好", "마이크: 적정",
        "Mikrofon: İdeal", "Мікрофон: Оптимально", "Mik: Optimal", "Mik: Optimal"
    },
    [DS_SIG_HOT] = {
        "Mic: Clipping!", "Mikro: Übersteuert!", "Mic: ¡Saturado!", "Micro : Écrêtage !",
        "Mic: Clipping!", "Mic: Saturado!", "Mic: Clipping!", "Mikr.: Przester!",
        "Микрофон: Перегруз!", "マイク: 音割れ注意!", "麦克风: 过载!", "마이크: 클리핑!",
        "Mikrofon: Aşırı!", "Мікрофон: Перегруз!", "Mik: Överstyrd!", "Mik: Kliping!"
    },
    [DS_TARGET_BAND_FMT] = {
        "Target: %s (%d–%d Hz)", "Ziel: %s (%d–%d Hz)", "Meta: %s (%d–%d Hz)", "Cible : %s (%d–%d Hz)",
        "Obiettivo: %s (%d–%d Hz)", "Meta: %s (%d–%d Hz)", "Doel: %s (%d–%d Hz)", "Cel: %s (%d–%d Hz)",
        "Цель: %s (%d–%d Гц)", "目標: %s (%d–%d Hz)", "目标区: %s (%d–%d Hz)", "목표 대역: %s (%d–%d Hz)",
        "Hedef: %s (%d–%d Hz)", "Ціль: %s (%d–%d Гц)", "Målzon: %s (%d–%d Hz)", "Target: %s (%d–%d Hz)"
    },
    [DS_LANG_TITLE] = {
        "Interface Language", "Oberflächensprache", "Idioma de la interfaz", "Langue de l'interface",
        "Lingua dell'interfaccia", "Idioma da interface", "Interfacetaal", "Język interfejsu",
        "Язык интерфейса", "表示言語", "界面语言", "인터페이스 언어",
        "Arayüz Dili", "Мова інтерфейсу", "Gränssnittsspråk", "Bahasa Antarmuka"
    },
    [DS_LIVE_NOW] = {
        "Now", "Akt.", "Actual", "Actuel",
        "Ora", "Atual", "Nu", "Teraz",
        "Сейчас", "現在", "当前", "현재",
        "Şimdi", "Зараз", "Nu", "Kini"
    },
    [DS_LIVE_MED] = {
        "Med", "Med.", "Med.", "Méd.",
        "Med.", "Med.", "Med.", "Med.",
        "Мед.", "中央値", "中位", "중앙값",
        "Med.", "Мед.", "Med.", "Med."
    },
    [X_DET_KEY_0] = {
        "Format / Codec", "Format / Codec", "Formato / Códec", "Format / Codec",
        "Formato / Codec", "Formato / Codec", "Formaat / Codec", "Format / Kodek",
        "Формат / Кодек", "形式 / コーデック", "格式 / 编码", "포맷 / 코덱",
        "Biçim / Kodek", "Формат / Кодек", "Format / Kodek", "Format / Kodek"
    },
    [X_DET_KEY_1] = {
        "Duration & Voiced Speech", "Dauer & erkannte Sprache", "Duración y voz activa", "Durée & parole voisée",
        "Durata e voce attiva", "Duração e fala ativa", "Duur & spraak", "Czas i mowa",
        "Длительность и речь", "再生時間と有声音", "总时长与浊音语音", "전체 길이 및 유성음 구간",
        "Süre ve Ötümlü Konuşma", "Тривалість і дзвінке мовлення", "Längd & tonande tal", "Durasi & Suara Berbunyi"
    },
    [X_DET_KEY_2] = {
        "Effective Bandwidth & SNR", "Bandbreite & Rauschabstand", "Ancho de banda y SNR", "Bande passante & RSB",
        "Banda e rapporto SNR", "Largura de banda e SNR", "Bandbreedte & SNR", "Pasmo i SNR",
        "Полоса и SNR", "有効帯域幅とSNR", "有效频宽与信噪比", "유효 대역폭 및 SNR",
        "Etkin Bant Genişliği ve SNR", "Ефективна смуга та SNR", "Effektiv bandbredd & SNR", "Lebar Pita Efektif & SNR"
    },
    [X_DET_KEY_3] = {
        "Peak / RMS / Clipping", "Pegel / RMS / Übersteuerung", "Pico / RMS / Saturación", "Crête / RMS / Écrêtage",
        "Picco / RMS / Clipping", "Pico / RMS / Ceifamento", "Piek / RMS / Clipping", "Szczyt / RMS / Przester",
        "Пик / RMS / Клиппинг", "ピーク / RMS / 音割れ", "峰值 / 有效值 / 削波", "피크 / RMS / 클리핑",
        "Tepe / RMS / Kırpılma", "Пік / RMS / Кліпінг", "Topp / RMS / Klippning", "Puncak / RMS / Kliping"
    },
    [X_DET_KEY_4] = {
        "Processing Engine", "Rechenkern", "Motor de cálculo", "Moteur d'analyse",
        "Motore di elaborazione", "Motor de cálculo", "Rekenkern", "Silnik obliczeń",
        "Движок обработки", "解析エンジン", "音频处理引擎", "분석 처리 엔진",
        "İşleme Motoru", "Рушій обробки", "Beräkningsmotor", "Mesin Pemroses"
    },
    [X_DET_KEY_5] = {
        "Modal Pitch (Median / Mean)", "Tonhöhe F0 (Median / Mittel)", "Tono F0 (Mediana / Media)", "Hauteur F0 (Médiane / Moy.)",
        "Tono F0 (Mediana / Media)", "Tom F0 (Mediana / Média)", "Grondtoon F0 (Med. / Gem.)", "Ton F0 (Mediana / Średnia)",
        "Тон F0 (Медиана / Сред.)", "基本音高 F0 (中央値 / 平均)", "常态基频 F0 (中位数 / 均值)", "모달 음높이 F0 (중앙값 / 평균)",
        "Modal Perde F0 (Medyan / Ort.)", "Модальний тон F0 (Медіана / Сер.)", "Grundton F0 (Median / Medel)", "Nada Modal F0 (Median / Rerata)"
    },
    [X_DET_KEY_6] = {
        "Intonation Spread (SD)", "Tonhöhen-Streuung (SD)", "Dispersión tonal (DE)", "Écart d'intonation (ET)",
        "Variazione tono (DS)", "Dispersão tonal (DP)", "Intonatiespreiding (SD)", "Rozrzut intonacji (SD)",
        "Разброс тона (SD)", "音高のばらつき (SD)", "语调波动幅度 (标准差)", "억양 변화폭 (표준편차)",
        "Tonlama Yayılımı (SS)", "Розкид інтонації (СКВ)", "Intonationsspridning (SD)", "Sebaran Intonasi (SD)"
    },
    [X_DET_KEY_7] = {
        "Pitch Range (Min · P10–P90 · Max)", "Spanne (Min · P10–P90 · Max)", "Rango (Mín · P10–P90 · Máx)", "Plage (Min · P10–P90 · Max)",
        "Gamma (Min · P10–P90 · Max)", "Faixa (Mín · P10–P90 · Máx)", "Bereik (Min · P10–P90 · Max)", "Zakres (Min · P10–P90 · Max)",
        "Диапазон (Min · P10–P90 · Max)", "音高範囲 (最小 · P10–P90 · 最大)", "音高范围 (最小 · P10–P90 · 最大)", "음높이 범위 (최소 · P10–P90 · 최대)",
        "Perde Aralığı (Min · P10–P90 · Maks)", "Діапазон (Мін · P10–P90 · Макс)", "TonOmfång (Min · P10–P90 · Max)", "Rentang Nada (Min · P10–P90 · Maks)"
    },
    [X_DET_KEY_8] = {
        "Core IQR (P25–P75)", "Kernbereich IQR (P25–P75)", "Rango central IQR (P25–P75)", "Cœur IQR (P25–P75)",
        "Nucleo IQR (P25–P75)", "Núcleo IQR (P25–P75)", "Kern IQR (P25–P75)", "Rdzeń IQR (P25–P75)",
        "Ядро IQR (P25–P75)", "中心四分位範囲 (P25–P75)", "核心四分位距 IQR (P25–P75)", "핵심 사분위 범위 IQR (P25–P75)",
        "Çekirdek IQR (P25–P75)", "Ядро IQR (P25–P75)", "Kärnområde IQR (P25–P75)", "Inti IQR (P25–P75)"
    },
    [X_DET_KEY_9] = {
        "Stability (Jitter / Shimmer / Fry)", "Stabilität (Jitter / Shimmer / Fry)", "Estabilidad (Jitter / Shimmer / Fry)", "Stabilité (Jitter / Shimmer / Fry)",
        "Stabilità (Jitter / Shimmer / Fry)", "Estabilidade (Jitter / Shimmer / Fry)", "Stabiliteit (Jitter / Shimmer / Fry)", "Stabilność (Jitter / Shimmer / Fry)",
        "Стабильность (Jitter / Shimmer / Fry)", "発声安定性 (Jitter / Shimmer / Fry)", "发声稳定性 (频率微扰 / 振幅微扰 / 气泡音)", "발성 안정성 (지터 / 시머 / 보컬 프라이)",
        "Kararlılık (Jitter / Shimmer / Fry)", "Стабільність (Jitter / Shimmer / Fry)", "Stabilitet (Jitter / Shimmer / Knarr)", "Stabilitas (Jitter / Shimmer / Fry)"
    },
    [X_DET_KEY_10] = {
        "Formants F1–F4", "Formanten F1–F4", "Formantes F1–F4", "Formants F1–F4",
        "Formanti F1–F4", "Formantes F1–F4", "Formanten F1–F4", "Formanty F1–F4",
        "Форманты F1–F4", "フォルマント F1–F4", "共振峰 F1–F4", "포먼트 F1–F4",
        "Formantlar F1–F4", "Форманти F1–F4", "Formanter F1–F4", "Forman F1–F4"
    },
    [X_DET_KEY_11] = {
        "Vocal Tract Length (VTL / ΔF)", "Stimmtrakt-Länge (VTL / ΔF)", "Longitud tracto vocal (VTL / ΔF)", "Conduit vocal (VTL / ΔF)",
        "Lunghezza tratto vocale (VTL / ΔF)", "Comprimento trato vocal (VTL / ΔF)", "Spraakkanaal-lengte (VTL / ΔF)", "Długość traktu (VTL / ΔF)",
        "Длина речевого тракта (VTL / ΔF)", "推定声道長 (VTL / ΔF)", "估算声道长度 (VTL / ΔF)", "성도 길이 (VTL / ΔF)",
        "Ses Yolu Uzunluğu (VTL / ΔF)", "Довжина мовленнєвого тракту (VTL / ΔF)", "Stämbandskanalens längd (VTL / ΔF)", "Panjang Saluran Vokal (VTL / ΔF)"
    },
    [X_DET_KEY_12] = {
        "Glottal Softness (H1–H2 / HNR)", "Stimmquelle (H1–H2 / HNR)", "Fuente glótica (H1–H2 / HNR)", "Douceur glottique (H1–H2 / HNR)",
        "Sorgente glottica (H1–H2 / HNR)", "Fonte glótica (H1–H2 / HNR)", "Stembron (H1–H2 / HNR)", "Źródło krtaniowe (H1–H2 / HNR)",
        "Мягкость смыкания (H1–H2 / HNR)", "声帯柔らかさ (H1–H2 / HNR)", "声门柔和度 (H1–H2 / 谐噪比)", "성문 부드러움 (H1–H2 / HNR)",
        "Glottal Yumuşaklık (H1–H2 / HNR)", "М'якість змикання (H1–H2 / HNR)", "Glottal mjukhet (H1–H2 / HNR)", "Kelembutan Glotal (H1–H2 / HNR)"
    },
    [X_DET_KEY_13] = {
        "Sibilant 'S' Centroid / Peak", "S-Laut Schwerpunkt / Spitze", "Sibilante 'S' Centro / Pico", "Sifflante 'S' Centroïde / Pic",
        "Sibilante 'S' Centro / Picco", "Sibilante 'S' Centro / Pico", "Sisklank 'S' Zwaartepunt / Piek", "Spółgłoska 'S' Środek / Szczyt",
        "Сибилянт «С» Центр / Пик", "サ行擦過音 'S' 重心 / ピーク", "齿擦音 'S' 频谱质心 / 峰值", "치찰음 'S' 무게중심 / 피크",
        "Sürtünmeli 'S' Merkez / Tepe", "Сибілянт «С» Центр / Пік", "S-ljud tyngdpunkt / topp", "Sibilan 'S' Sentroid / Puncak"
    },
    [X_AND_WELCOME_DESC] = {
        "Choose an audio or video file, share a voice clip from another app, or record live with your microphone.\nEverything runs 100% offline — analyzing pitch, vocal tract size, vowel clarity, softness, and 'S' sharpness.", "Wähle eine Audio- oder Videodatei, teile einen Sprachclip aus einer anderen App oder nimm direkt per Mikrofon auf.\nAlles läuft 100% offline — Tonhöhe, Vokaltraktgröße, Vokal-Klarheit, Weichheit und 'S'-Schärfe.", "Elige un archivo de audio o vídeo, comparte una nota de voz desde otra app o graba en vivo con el micrófono.\nTodo funciona 100% sin conexión: tono, resonancia, vocales, suavidad y nitidez de la 'S'.", "Choisissez un fichier audio ou vidéo, partagez un mémo vocal ou enregistrez en direct au micro.\n100% hors ligne : hauteur, résonance, clarté des voyelles, douceur vocale et netteté du 'S'.",
        "Scegli un file audio o video, condividi una nota vocale da un'altra app o registra dal vivo col microfono.\nTutto 100% offline: intonazione, risonanza, chiarezza vocalica, morbidezza e suono 'S'.", "Escolha um arquivo de áudio ou vídeo, compartilhe um áudio de outro app ou grave ao vivo pelo microfone.\nTudo 100% offline: tom, trato vocal, clareza das vogais, suavidade e som do 'S'.", "Kies een audio- of videobestand, deel een spraakclip vanuit een andere app of neem live op via je microfoon.\nAlles werkt 100% offline: toonhoogte, resonantie, klinkers, zachtheid en 'S'-scherpte.", "Wybierz plik audio lub wideo, udostępnij nagranie z innej aplikacji albo nagraj głos na żywo przez mikrofon.\nWszystko działa 100% offline: wysokość tonu, rezonans, samogłoski, miękkość i spółgłoska 'S'.",
        "Выберите аудио или видео, поделитесь голосовым сообщением из другого приложения или запишите голос вживую.\nАнализ полностью оффлайн: высота (F0), резонанс, гласные, мягкость и звук 'С'.", "音声・動画ファイルを選択、他アプリから共有、またはマイクでライブ録音してください。\nすべて完全オフラインで、ピッチ・声道共鳴・母音・声質・サ行の明瞭度を解析します。", "选择音频或视频文件、从其他应用分享语音片段，或使用麦克风实时录音。\n全程 100% 离线运行——精准分析基频音高、声道共鸣、元音明亮度、柔和度与擦音清晰度。", "오디오·비디오 파일을 선택하거나, 다른 앱에서 음성 클립을 공유하거나, 마이크로 실시간 녹음하세요.\n모든 분석은 100% 오프라인으로 작동하며 음높이, 성도 공명, 모음 선명도, 부드러움, 치찰음을 분석합니다.",
        "Bir ses veya video dosyası seçin, başka bir uygulamadan ses paylaşın ya da mikrofonla canlı kaydedin.\nHer şey %100 çevrimdışı çalışır — perde, ses yolu rezonansı, ünlü netliği, yumuşaklık ve 'S' keskinliğini analiz eder.", "Виберіть аудіо- чи відеофайл, поділіться голосовим записом з іншого додатка або запишіть наживо через мікрофон.\nУсе працює 100% офлайн — аналіз висоти тону, резонансу, голосних, м’якості та чіткості звуку «С».", "Välj en ljud- eller videofil, dela ett röstklipp från en annan app eller spela in live med mikrofonen.\nAllt körs 100% offline — analyserar tonhöjd, ansatsrörsresonans, vokalklarhet, mjukhet och 'S'-skärpa.", "Pilih file audio atau video, bagikan klip suara dari aplikasi lain, atau rekam langsung dengan mikrofon.\nSemua berjalan 100% luring — menganalisis nada, resonansi saluran vokal, kejernihan vokal, kelembutan, dan ketajaman 'S'."
    },
    [X_AND_GUIDE_STEP1_SUB] = {
        "Tap Choose Audio File to open audio or video clips, share from another app, or tap Live Record to use the microphone.", "Tippe auf Audiodatei wählen für Audio/Video, teile direkt aus anderen Apps oder nutze Live-Aufnahme.", "Toca Elegir archivo para abrir audio o vídeo, comparte desde otra app o usa Grabar en vivo.", "Appuyez sur Choisir un fichier audio, partagez depuis une app ou utilisez Enregistrement direct.",
        "Tocca Scegli file audio per audio/video, condividi da un'altra app oppure avvia Registra dal vivo.", "Toque em Escolher arquivo para áudio/vídeo, compartilhe de outro app ou use Gravar ao vivo.", "Tik op Audiobestand kiezen, deel vanuit een andere app of tik op Live opnemen.", "Kliknij Wybierz plik, udostępnij z innej aplikacji albo wybierz Nagrywanie na żywo.",
        "Нажмите «Выбрать аудио» для аудио/видео, поделитесь из другого приложения или включите микрофон.", "「音声ファイルを選択」で音声・動画を開くか、他アプリから共有、またはライブ録音を使います。", "点击“选择音频文件”打开音视频片段，从其他应用分享，或点击“实时录音”使用麦克风。", "‘오디오 파일 선택’을 눌러 오디오/비디오를 열거나, 다른 앱에서 공유하거나, ‘실시간 녹음’을 사용하세요.",
        "Ses/video açmak için Ses Dosyası Seç'e dokunun, başka uygulamadan paylaşın veya Canlı Kayıt'ı kullanın.", "Натисніть «Вибрати аудіофайл» для відкриття аудіо/відео, поділіться з іншого додатка або увімкніть запис наживо.", "Tryck på Välj ljudfil för ljud/video, dela från en annan app eller tryck på Liveinspelning för mikrofonen.", "Ketuk Pilih File Audio untuk membuka klip audio/video, bagikan dari aplikasi lain, atau ketuk Rekam Langsung."
    },
    [X_AND_OFFLINE_PILL] = {
        "100% Offline", "100% Offline", "100% Sin conexión", "100% Hors ligne",
        "100% Offline", "100% Offline", "100% Offline", "100% Offline",
        "100% Оффлайн", "完全オフライン", "100% 离线", "100% 오프라인",
        "%100 Çevrimdışı", "100% Офлайн", "Helt offline", "100% Luring"
    },
    [X_AND_FORMATS_PILL] = {
        "Audio & Video", "Audio & Video", "Audio y Vídeo", "Audio & Vidéo",
        "Audio e Video", "Áudio e Vídeo", "Audio en Video", "Audio i Wideo",
        "Аудио и Видео", "音声・動画対応", "音频与视频", "오디오 및 비디오",
        "Ses ve Video", "Аудіо та Відео", "Ljud & Video", "Audio dan Video"
    },
    [X_AND_PILLARS_PILL] = {
        "5 Voice Pillars", "5 Stimm-Säulen", "5 Pilares Vocales", "5 Piliers Vocaux",
        "5 Pilastri Vocali", "5 Pilares Vocais", "5 Stempijlers", "5 Filarów Głosu",
        "5 Опор Голоса", "5つの音声指標", "5 项声音指标", "5대 음성 지표",
        "5 Ses Sütunu", "5 Опор Голосу", "5 Röstpelare", "5 Pilar Suara"
    },
    [X_AND_SHORT_BRAND] = {
        "Voice Analyzer", "Stimm-Analyzer", "Analizador Vocal", "Analyseur Vocal",
        "Analisi Vocale", "Analisador Vocal", "Stem-Analyzer", "Analizator Głosu",
        "Анализ Голоса", "音声アナライザー", "语音声学分析", "음성 분석기",
        "Ses Analizörü", "Аналіз Голосу", "Röstanalysator", "Analisis Suara"
    },
    [X_AND_PLAY] = {
        "Play", "Abspielen", "Reproducir", "Lire",
        "Riproduci", "Ouvir", "Afspelen", "Odtwórz",
        "Играть", "再生", "播放", "재생",
        "Oynat", "Відтворити", "Spela", "Putar"
    },
    [X_AND_STOP] = {
        "Stop", "Stopp", "Detener", "Arrêter",
        "Ferma", "Parar", "Stop", "Stop",
        "Стоп", "停止", "停止", "정지",
        "Durdur", "Стоп", "Stopp", "Berhenti"
    },
    [X_AND_PAUSE] = {
        "Pause", "Pause", "Pausa", "Pause",
        "Pausa", "Pausa", "Pauze", "Pauza",
        "Пауза", "一時停止", "暂停", "일시정지",
        "Duraklat", "Пауза", "Paus", "Jeda"
    },
    [X_AND_TAP_PITCH_TIMELINE_HINT] = {
        "Tap Pitch Over Time to play from there · Drag while paused to inspect Hz", "Tippe im Tonhöhenverlauf zum Abspielen · Im Pausemodus ziehen zum Prüfen", "Toca la línea de tono para reproducir · Arrastra en pausa para ver Hz", "Touchez la courbe pour écouter · Glissez en pause pour inspecter les Hz",
        "Tocca il grafico per riprodurre · Trascina in pausa per ispezionare gli Hz", "Toque no gráfico para ouvir · Arraste em pausa para inspecionar os Hz", "Tik om vanaf daar af te spelen · Sleep tijdens pauze om Hz te bekijken", "Dotknij wykres, aby odtworzyć · Przeciągnij podczas pauzy, aby zbadać Hz",
        "Коснитесь графика для воспроизведения · Проведите на паузе для проверки Гц", "タップでその位置から再生・一時停止中のドラッグでHzを確認", "点击音高曲线从该处播放 · 暂停时拖动可查看精确 Hz", "곡선을 탭하면 해당 위치부터 재생 · 일시정지 중 드래그하여 Hz 확인",
        "Oynatmak için perde grafiğine dokunun · Hz incelemek için duraklatıp sürükleyin", "Торкніться графіка для відтворення · Перетягніть на паузі для перевірки Гц", "Tryck på tonhöjdskurvan för att spela · Dra under paus för att granska Hz", "Ketuk grafik nada untuk memutar dari titik itu · Seret saat jeda untuk melihat Hz"
    },
    [X_AND_PAUSED_INSPECT_FMT] = {
        "❚❚ Paused at %.2fs · Tap point to play", "❚❚ Pausiert bei %.2fs · Tippen zum Abspielen", "❚❚ En pausa en %.2fs · Toca para reproducir", "❚❚ En pause à %.2fs · Touchez pour lire",
        "❚❚ In pausa a %.2fs · Tocca per riprodurre", "❚❚ Pausado em %.2fs · Toque para ouvir", "❚❚ Gepauzeerd op %.2fs · Tik om af te spelen", "❚❚ Pauza w %.2fs · Dotknij, aby odtworzyć",
        "❚❚ Пауза на %.2f с · Коснитесь для игры", "❚❚ %.2f秒で一時停止中・タップで再生", "❚❚ 已暂停于 %.2f秒 · 点击位置播放", "❚❚ %.2f초에서 일시정지 · 탭하여 재생",
        "❚❚ %.2fs noktasında duraklatıldı · Oynatmak için dokunun", "❚❚ Пауза на %.2f с · Торкніться для гри", "❚❚ Pausad vid %.2fs · Tryck för att spela", "❚❚ Dijeda pada %.2fd · Ketuk untuk memutar"
    },
    [X_AND_UNREADABLE_URI_ERROR] = {
        "Direct file access blocked. Use Open Audio to pick it.", "Direktzugriff blockiert. Bitte „Audiodatei öffnen“ nutzen.", "Acceso directo bloqueado. Usa «Abrir audio».", "Accès direct bloqué. Utilisez « Ouvrir audio ».",
        "Accesso diretto bloccato. Usa «Apri audio».", "Acesso direto bloqueado. Use «Abrir áudio».", "Directe toegang geblokkeerd. Gebruik 'Audio openen'.", "Dostęp zablokowany. Użyj „Otwórz audio”.",
        "Прямой доступ закрыт. Нажмите «Открыть аудио».", "直接アクセス不可。「音声を開く」を使用してください。", "直接文件访问受限，请使用“打开音频”选择文件。", "직접 파일 접근이 차단되었습니다. ‘오디오 열기’를 사용하세요.",
        "Doğrudan dosya erişimi engellendi. Seçmek için Ses Aç'ı kullanın.", "Прямий доступ заблоковано. Скористайтеся кнопкою «Відкрити аудіо».", "Direkt filåtkomst blockerad. Använd Öppna ljud för att välja filen.", "Akses file langsung diblokir. Gunakan Buka Audio untuk memilihnya."
    },
    [X_AND_MISSING_URI_ERROR] = {
        "Selected audio file could not be found or opened.", "Die gewählte Audiodatei wurde nicht gefunden oder konnte nicht geöffnet werden.", "No se pudo encontrar o abrir el archivo de audio seleccionado.", "Le fichier audio sélectionné est introuvable ou illisible.",
        "Impossibile trovare o aprire il file audio selezionato.", "Não foi possível encontrar ou abrir o arquivo de áudio selecionado.", "Het geselecteerde audiobestand kon niet worden gevonden of geopend.", "Nie udało się znaleźć lub otworzyć wybranego pliku audio.",
        "Не удалось найти или открыть выбранный аудиофайл.", "選択された音声ファイルが見つからないか、開けませんでした。", "找不到或无法打开所选音频文件。", "선택한 오디오 파일을 찾을 수 없거나 열 수 없습니다.",
        "Seçilen ses dosyası bulunamadı veya açılamadı.", "Вибраний аудіофайл не знайдено або не вдалося відкрити.", "Den valda ljudfilen kunde inte hittas eller öppnas.", "File audio yang dipilih tidak ditemukan atau tidak dapat dibuka."
    },
    [X_AND_PLAY_FROM_FMT] = {
        "▶ Play from %.1fs", "▶ Ab %.1fs abspielen", "▶ Reproducir desde %.1fs", "▶ Lire dès %.1fs",
        "▶ Riproduci da %.1fs", "▶ Ouvir de %.1fs", "▶ Speel vanaf %.1fs", "▶ Odtwórz od %.1fs",
        "▶ С %.1f с", "▶ %.1f秒から再生", "▶ 从 %.1f秒播放", "▶ %.1f초부터 재생",
        "▶ %.1fs'den oynat", "▶ Відтворити з %.1f с", "▶ Spela från %.1fs", "▶ Putar dari %.1fd"
    },
    [X_AND_TAP_SEGMENT_HINT] = {
        "Tap any 0.5s row to jump & play from that segment", "Tippe auf ein 0,5s-Segment, um ab dort abzuspielen", "Toca cualquier fila de 0,5s para reproducir ese tramo", "Touchez une ligne de 0,5s pour écouter ce segment",
        "Tocca una riga da 0,5s per riprodurre quel segmento", "Toque em uma linha de 0,5s para ouvir esse trecho", "Tik op een 0,5s-rij om vanaf dat punt af te spelen", "Dotknij wiersza 0,5s, aby odtworzyć ten fragment",
        "Нажмите на строку 0,5 с для воспроизведения этого отрезка", "0.5秒ごとの行をタップするとその区間から再生します", "点击任意 0.5 秒分段行即可跳转并从该处播放", "0.5초 구간 행을 탭하면 해당 위치로 이동하여 재생합니다",
        "O bölümden oynatmak için herhangi bir 0,5 sn satırına dokunun", "Торкніться будь-якого рядка 0,5 с, щоб відтворити з цього відрізка", "Tryck på valfri 0,5s-rad för att hoppa dit och spela upp", "Ketuk baris 0,5d mana saja untuk melompat & memutar segmen tersebut"
    },
    [X_AND_SAVE] = {
        "Save", "Speichern", "Guardar", "Enregistrer",
        "Salva", "Salvar", "Opslaan", "Zapisz",
        "Сохранить", "保存", "保存", "저장",
        "Kaydet", "Зберегти", "Spara", "Simpan"
    },
    [X_AND_SHARE] = {
        "Share", "Teilen", "Compartir", "Partager",
        "Condividi", "Compartilhar", "Delen", "Udostępnij",
        "Поделиться", "共有", "分享", "공유",
        "Paylaş", "Поділитися", "Dela", "Bagikan"
    },
    [X_AND_CANCEL] = {
        "Cancel", "Abbrechen", "Cancelar", "Annuler",
        "Annulla", "Cancelar", "Annuleren", "Anuluj",
        "Отмена", "キャンセル", "取消", "취소",
        "İptal", "Скасувати", "Avbryt", "Batal"
    },
    [X_AND_SHOW_TIPS] = {
        "Show Coaching Tips", "Tipps einblenden", "Mostrar consejos", "Afficher conseils",
        "Mostra consigli", "Mostrar dicas", "Tips tonen", "Pokaż wskazówki",
        "Показать советы", "コーチングを表示", "显示训练建议", "코칭 팁 보기",
        "Koçluk İpuçlarını Göster", "Показати поради", "Visa rösttips", "Tampilkan Tips Latihan"
    },
    [X_AND_RESET_DEFAULTS] = {
        "Reset to Defaults", "Standardwerte wiederherstellen", "Restablecer ajustes", "Réinitialiser",
        "Ripristina predefiniti", "Restaurar padrão", "Standaard herstellen", "Przywróć domyślne",
        "Сбросить настройки", "初期設定に戻す", "恢复默认设置", "기본값으로 초기화",
        "Varsayılanlara Sıfırla", "Скинути налаштування", "Återställ standard", "Atur Ulang ke Awal"
    },
    [X_AND_RESET_DONE] = {
        "Settings reset to defaults.", "Einstellungen zurückgesetzt.", "Ajustes restablecidos.", "Paramètres réinitialisés.",
        "Impostazioni ripristinate.", "Configurações restauradas.", "Instellingen hersteld.", "Przywrócono domyślne ustawienia.",
        "Настройки сброшены.", "設定をリセットしました。", "已恢复默认设置。", "설정이 기본값으로 초기화되었습니다.",
        "Ayarlar varsayılanlara sıfırlandı.", "Налаштування скинуто до стандартних.", "Inställningarna har återställts.", "Pengaturan dikembalikan ke awal."
    },
    [X_AND_EXPORTING] = {
        "Preparing export…", "Export wird vorbereitet…", "Preparando exportación…", "Préparation de l'export…",
        "Preparazione esportazione…", "Preparando exportação…", "Export voorbereiden…", "Przygotowywanie eksportu…",
        "Подготовка экспорта…", "エクスポート準備中…", "正在准备导出…", "내보내기 준비 중…",
        "Dışa aktarma hazırlanıyor…", "Підготовка експорту…", "Förbereder export…", "Menyiapkan ekspor…"
    },
    [X_AND_SAVING] = {
        "Saving file…", "Datei wird gespeichert…", "Guardando archivo…", "Enregistrement…",
        "Salvataggio…", "Salvando arquivo…", "Bestand opslaan…", "Zapisywanie pliku…",
        "Сохранение файла…", "保存中…", "正在保存文件…", "파일 저장 중…",
        "Dosya kaydediliyor…", "Збереження файлу…", "Sparar fil…", "Menyimpan file…"
    },
    [X_AND_MIC_LEVEL] = {
        "Mic Level", "Mikrofonpegel", "Nivel de micro", "Niveau micro",
        "Livello microfono", "Nível do mic", "Mic-niveau", "Poziom mikrofonu",
        "Уровень микрофона", "マイク音量", "麦克风电平", "마이크 입력 레벨",
        "Mikrofon Seviyesi", "Рівень мікрофона", "Mikrofonnivå", "Level Mikrofon"
    },
    [X_AND_LEFT_SUFFIX] = {
        "left", "übrig", "rest.", "rest.",
        "rim.", "rest.", "over", "pozost.",
        "ост.", "残り", "剩余", "남음",
        "kaldı", "залиш.", "kvar", "tersisa"
    },
    [X_AND_RECORDING_BADGE] = {
        "REC", "AUFN", "GRAB", "ENR",
        "REG", "GRAV", "OPN", "NAG",
        "ЗАП", "録音中", "录音", "녹음",
        "KAYIT", "ЗАП", "INSP", "REKAM"
    },
    [X_AND_MIC_QUIET] = {
        "Quiet", "Leise", "Bajo", "Faible",
        "Basso", "Baixo", "Zacht", "Cicho",
        "Тихо", "小さい", "偏弱", "작음",
        "Sessiz", "Тихо", "Låg", "Pelan"
    },
    [X_AND_MIC_GOOD] = {
        "Good", "Gut", "Bien", "Bon",
        "Buono", "Bom", "Goed", "Dobry",
        "Хорошо", "適正", "良好", "양호",
        "İyi", "Добре", "Bra", "Baik"
    },
    [X_AND_MIC_LOUD] = {
        "Loud", "Laut", "Alto", "Fort",
        "Forte", "Alto", "Luid", "Głośno",
        "Громко", "過大", "过载", "큼",
        "Yüksek", "Гучно", "Hög", "Keras"
    },
    [X_AND_DISCARDED_TOAST] = {
        "Recording cancelled.", "Aufnahme abgebrochen.", "Grabación cancelada.", "Enregistrement annulé.",
        "Registrazione annullata.", "Gravação cancelada.", "Opname geannuleerd.", "Nagrywanie anulowane.",
        "Запись отменена.", "録音をキャンセルしました。", "录音已取消。", "녹음이 취소되었습니다.",
        "Kayıt iptal edildi.", "Запис скасовано.", "Inspelningen avbröts.", "Perekaman dibatalkan."
    },
    [X_AND_METRIC_MEDIAN_PITCH] = {
        "Median Pitch (F0)", "Mittlere Tonhöhe (F0)", "Tono medio (F0)", "Hauteur médiane (F0)",
        "Tono mediano (F0)", "Tom mediano (F0)", "Mediane toonhoogte (F0)", "Mediana wysokości (F0)",
        "Медиана тона (F0)", "中央値ピッチ (F0)", "中位音高 (F0)", "중앙 음높이 (F0)",
        "Medyan Perde (F0)", "Медіана тону (F0)", "Mediantonhöjd (F0)", "Nada Median (F0)"
    },
    [X_AND_METRIC_INTONATION] = {
        "Intonation SD", "Intonations-Streuung", "Variación tonal (SD)", "Variation d'intonation",
        "Variazione intonazione", "Variação tonal (SD)", "Intonatiespreiding", "Zmienność intonacji",
        "Разброс интонации", "抑揚の幅 (SD)", "语调起伏 (SD)", "억양 변화폭 (SD)",
        "Tonlama Sapması (SD)", "Варіація інтонації (SD)", "Intonationsspridning", "Variasi Intonasi (SD)"
    },
    [X_AND_METRIC_SPAN] = {
        "Typical Span (P10–P90)", "Stimmumfang (P10–P90)", "Rango habitual (P10–P90)", "Étendue (P10–P90)",
        "Estensione tipica (P10–P90)", "Faixa típica (P10–P90)", "Typisch bereik (P10–P90)", "Typowy zakres (P10–P90)",
        "Диапазон (P10–P90)", "標準レンジ (P10–P90)", "常用音域 (P10–P90)", "일반 음역 (P10–P90)",
        "Tipik Aralık (P10–P90)", "Типовий діапазон (P10–P90)", "Typiskt omfång (P10–P90)", "Rentang Umum (P10–P90)"
    },
    [X_AND_METRIC_JITTER_FRY] = {
        "Jitter / Vocal Fry", "Jitter / Knarranteil", "Jitter / Fry vocal", "Jitter / Fry vocal",
        "Jitter / Fry vocale", "Jitter / Fry vocal", "Jitter / Stemkraak", "Jitter / Chrypka (Fry)",
        "Джиттер / Вокал-фрай", "ジッター / ボーカルフライ", "频率微扰 / 气泡音", "지터 / 보컬 프라이",
        "Jitter / Vokal Fry", "Джитер / Вокал-фрай", "Jitter / Knarr (Fry)", "Jitter / Fry Vokal"
    },
    [X_AND_METRIC_F1_F2] = {
        "F1 / F2 Median", "F1 / F2 Median", "F1 / F2 Mediana", "F1 / F2 Médiane",
        "F1 / F2 Mediana", "F1 / F2 Mediana", "F1 / F2 Mediaan", "Mediana F1 / F2",
        "Медиана F1 / F2", "F1 / F2 中央値", "F1 / F2 中位数", "F1 / F2 중앙값",
        "F1 / F2 Medyan", "Медіана F1 / F2", "Median F1 / F2", "Median F1 / F2"
    },
    [X_AND_METRIC_F3_F4] = {
        "F3 / F4 Median", "F3 / F4 Median", "F3 / F4 Mediana", "F3 / F4 Médiane",
        "F3 / F4 Mediana", "F3 / F4 Mediana", "F3 / F4 Mediaan", "Mediana F3 / F4",
        "Медиана F3 / F4", "F3 / F4 中央値", "F3 / F4 中位数", "F3 / F4 중앙값",
        "F3 / F4 Medyan", "Медіана F3 / F4", "Median F3 / F4", "Median F3 / F4"
    },
    [X_AND_METRIC_VTL] = {
        "Vocal Tract (VTL)", "Vokaltraktlänge (VTL)", "Tracto vocal (VTL)", "Tractus vocal (VTL)",
        "Tratto vocale (VTL)", "Trato vocal (VTL)", "Spraakkanaal (VTL)", "Długość traktu (VTL)",
        "Длина реч. тракта", "推定声道長 (VTL)", "声道长度 (VTL)", "성도 길이 (VTL)",
        "Ses Yolu (VTL)", "Довжина тракту (VTL)", "Ansatsrör (VTL)", "Saluran Vokal (VTL)"
    },
    [X_AND_METRIC_H1_H2_HNR] = {
        "H1–H2 / HNR", "H1–H2 / HNR", "H1–H2 / HNR", "H1–H2 / HNR",
        "H1–H2 / HNR", "H1–H2 / HNR", "H1–H2 / HNR", "H1–H2 / HNR",
        "H1–H2 / HNR", "H1–H2 / HNR", "H1–H2 / 谐噪比", "H1–H2 / 배음비",
        "H1–H2 / HNR", "H1–H2 / ГШС", "H1–H2 / HNR", "H1–H2 / HNR"
    },
    [X_AND_DET_FORMAT] = {
        "Format / Codec", "Format / Codec", "Formato / Códec", "Format / Codec",
        "Formato / Codec", "Formato / Codec", "Formaat / Codec", "Format / Kodek",
        "Формат / Кодек", "形式 / コーデック", "格式 / 编解码器", "형식 / 코덱",
        "Biçim / Kodek", "Формат / Кодек", "Format / Kodek", "Format / Kodek"
    },
    [X_AND_DET_DURATION] = {
        "Duration", "Dauer", "Duración", "Durée",
        "Durata", "Duração", "Duur", "Czas trwania",
        "Длительность", "再生時間", "时长", "길이",
        "Süre", "Тривалість", "Längd", "Durasi"
    },
    [X_AND_DET_SIGNAL] = {
        "Signal / Noise / Gain", "Signal / Rauschen / Pegel", "Señal / Ruido / Ganancia", "Signal / Bruit / Gain",
        "Segnale / Rumore / Guadagno", "Sinal / Ruído / Ganho", "Signaal / Ruis / Versterking", "Sygnał / Szum / Wzmocn.",
        "Сигнал / Шум / Усиление", "信号 / ノイズ / ゲイン", "信号 / 噪声 / 增益", "신호 / 잡음 / 게인",
        "Sinyal / Gürültü / Kazanç", "Сигнал / Шум / Підсилення", "Signal / Brus / Förstärkn.", "Sinyal / Derau / Penguatan"
    },
    [X_AND_DET_FRAMES] = {
        "frames", "Frames", "marcos", "trames",
        "fotogrammi", "quadros", "frames", "ramek",
        "кадров", "フレーム", "帧", "프레임",
        "kare", "кадрів", "ramar", "bingkai"
    },
    [X_AND_DET_VOWEL_FRAMES] = {
        "Vowel Frames", "Vokal-Frames", "Marcos vocálicos", "Trames vocaliques",
        "Fotogrammi vocali", "Quadros vocálicos", "Klinkerframes", "Ramki samogłosek",
        "Кадры гласных", "母音フレーム数", "元音帧数", "모음 프레임",
        "Ünlü Kareleri", "Кадри голосних", "Vokalramar", "Bingkai Vokal"
    },
    [X_AND_MIC_MODE_FILTER] = {
        "Voice Filter", "Sprachfilter", "Filtro de voz", "Filtre vocal",
        "Filtro voce", "Filtro de voz", "Spraakfilter", "Filtr głosu",
        "Фильтр речи", "音声フィルター", "人声降噪", "음성 필터",
        "Ses Filtresi", "Фільтр мовлення", "Röstfilter", "Filter Suara"
    },
    [X_AND_MIC_MODE_RAW] = {
        "Raw / Studio", "Roh / Studio", "Bruto / Estudio", "Brut / Studio",
        "Grezzo / Studio", "Bruto / Estúdio", "Ruw / Studio", "Surowy / Studio",
        "Сырой / Студия", "未処理 / スタジオ", "原生 / 录音棚", "원음 / 스튜디오",
        "Ham / Stüdyo", "Сирий / Студія", "Rå / Studio", "Mentah / Studio"
    },
    [X_AND_MIC_MODE_HINT_FILTER] = {
        "Reduces background & room noise during live capture (recommended on phones).", "Reduziert Hintergrund- und Raumgeräusche bei der Live-Aufnahme (Standard).", "Reduce el ruido de fondo durante la grabación en vivo (recomendado en móviles).", "Réduit le bruit ambiant lors de l'enregistrement en direct (recommandé).",
        "Riduce il rumore ambientale durante la registrazione live (consigliato).", "Reduz o ruído ambiente durante a gravação ao vivo (recomendado).", "Vermindert achtergrondgeluid tijdens live opnames (aanbevolen).", "Redukuje szum tła podczas nagrywania na żywo (zalecane w telefonach).",
        "Подавляет фоновый шум при живой записи (рекомендуется для телефона).", "ライブ録音時の周囲のノイズを抑えます（通常はこちらを推奨）。", "在实时录音时抑制环境与房间底噪（手机端推荐开启）。", "실시간 녹음 중 주변 및 실내 소음을 줄여줍니다 (스마트폰 권장).",
        "Canlı kayıt sırasında arka plan ve oda gürültüsünü azaltır (telefonlarda önerilir).", "Зменшує фоновий і кімнатний шум під час запису наживо (рекомендовано для телефонів).", "Minskar bakgrunds- och rumsbrus vid liveinspelning (rekommenderas på telefon).", "Mengurangi kebisingan latar & ruangan saat perekaman langsung (disarankan di ponsel)."
    },
    [X_AND_MIC_MODE_HINT_RAW] = {
        "Bypasses Android voice processing for truer formants & timbre in quiet rooms.", "Umgeht Handy-Filter für unverfälschte Formanten & Klangfarbe in ruhigen Räumen.", "Evita filtros del sistema para formantes más puros en salas silenciosas.", "Contourne les filtres système pour des formants plus fidèles en lieu calme.",
        "Esclude i filtri di sistema per formanti più fedeli in stanze silenziose.", "Ignora filtros do sistema para formantes mais fiéis em locais silenciosos.", "Omzeilt systeemfilters voor zuiverdere formanten in stille ruimtes.", "Omija filtry systemu dla wierniejszych formantów w cichych pokojach.",
        "Отключает системную обработку для точных формант и тембра в тишине.", "OSの音声処理をバイパスし、静かな部屋でより正確なフォルマントを計測します。", "绕过系统语音处理，在安静环境中保留更真实的共振峰与音色。", "조용한 실내에서 더 정확한 포먼트와 음색을 위해 시스템 음성 처리를 우회합니다.",
        "Sessiz odalarda daha doğal formantlar ve tını için sistem ses işlemeyi devre dışı bırakır.", "Вимикає системну обробку звуку для точніших формант і тембру в тихих кімнатах.", "Kringgår systemets röstfilter för renare formanter och klang i tysta rum.", "Melewati pemrosesan suara sistem untuk forman & warna suara lebih murni di ruang tenang."
    },
    [X_AND_BOOST_HINT] = {
        "Normalizes quiet clips for clear playback and exported WAV audio.", "Hebt leise Aufnahmen für Wiedergabe und WAV-Export sauber an.", "Normaliza clips bajos para reproducción y audio WAV exportado.", "Normalise les extraits faibles pour la lecture et l'export WAV.",
        "Normalizza le clip basse per riproduzione ed esportazione WAV.", "Normaliza gravações baixas para reprodução e exportação WAV.", "Normaliseert zachte opnames voor weergave en WAV-export.", "Normalizuje ciche nagrania do odsłuchu i eksportu WAV.",
        "Нормализует тихие записи для воспроизведения и экспорта WAV.", "小さな音量の録音を再生・WAV保存時に聴きやすい音量に調整します。", "自动标准化轻声片段，使回放和导出的 WAV 音量清晰饱满。", "작은 녹음 음량을 정규화하여 선명하게 재생하고 WAV로 내보냅니다.",
        "Net oynatma ve dışa aktarılan WAV sesi için kısık kayıtları dengeler.", "Нормалізує тихі записи для чіткого відтворення та експорту WAV.", "Normaliserar tysta klipp för tydlig uppspelning och exporterat WAV-ljud.", "Menormalkan klip pelan agar pemutaran dan ekspor WAV terdengar jelas."
    },
    [X_AND_ON_WORD] = {
        "ON", "EIN", "SÍ", "OUI",
        "SÌ", "SIM", "AAN", "WŁ",
        "ВКЛ", "オン", "开", "켜짐",
        "AÇIK", "УВІМК", "PÅ", "AKTIF"
    },
    [X_AND_OFF_WORD] = {
        "OFF", "AUS", "NO", "NON",
        "NO", "NÃO", "UIT", "WYŁ",
        "ВЫКЛ", "オフ", "关", "꺼짐",
        "KAPALI", "ВИМК", "AV", "MATI"
    },
    [X_AND_ACTIVE_DRILL_TITLE] = {
        "Practice Drill", "Aktive Übung", "Ejercicio práctico", "Exercice guidé",
        "Esercizio attivo", "Exercício ativo", "Oefening", "Ćwiczenie",
        "Упражнение", "練習ドリル", "跟练项目", "실습 훈련",
        "Uygulama Egzersizi", "Практична вправа", "Övning", "Latihan Praktik"
    },
    [X_AND_TAP_CHART_HINT] = {
        "Touch & drag chart to inspect values", "Diagramm antippen & ziehen für genaue Werte", "Toca y arrastra en el gráfico para ver valores", "Touchez et glissez sur le graphe pour inspecter",
        "Tocca e trascina sul grafico per i dettagli", "Toque e arraste no gráfico para inspecionar", "Tik en sleep op de grafiek voor waarden", "Dotknij i przeciągnij wykres, aby sprawdzić dane",
        "Коснитесь графика и проведите для просмотра значений", "グラフをタッチ＆ドラッグして数値を確認できます", "触摸并拖动图表可查看详细数值", "차트를 터치하고 드래그하여 수치를 확인하세요",
        "Değerleri incelemek için grafiğe dokunup sürükleyin", "Торкніться й перетягніть графік для перегляду значень", "Rör och dra i diagrammet för att se värden", "Sentuh & seret grafik untuk memeriksa nilai"
    },
    [X_AND_OPEN_F1_FMT] = {
        "Open F1=%.0f", "Offenes F1=%.0f", "F1 abierta=%.0f", "F1 ouvert=%.0f",
        "F1 aperta=%.0f", "F1 aberto=%.0f", "Open F1=%.0f", "Otwarte F1=%.0f",
        "Откр. F1=%.0f", "開母音 F1=%.0f", "开口 F1=%.0f", "개모음 F1=%.0f",
        "Açık F1=%.0f", "Відкр. F1=%.0f", "Öppen F1=%.0f", "F1 terbuka=%.0f"
    },
    [X_AND_VOWEL_F1_TIP_FMT] = {
        "F1 (Openness): %.0f Hz", "F1 (Öffnung): %.0f Hz", "F1 (Apertura): %.0f Hz", "F1 (Ouverture) : %.0f Hz",
        "F1 (Apertura): %.0f Hz", "F1 (Abertura): %.0f Hz", "F1 (Opening): %.0f Hz", "F1 (Otwartość): %.0f Hz",
        "F1 (Открытость): %.0f Hz", "F1 (口の開き): %.0f Hz", "F1 (开口度): %.0f Hz", "F1 (개구도): %.0f Hz",
        "F1 (Açıklık): %.0f Hz", "F1 (Відкритість): %.0f Hz", "F1 (Öppenhet): %.0f Hz", "F1 (Bukaan): %.0f Hz"
    },
    [X_AND_VOWEL_F2_TIP_FMT] = {
        "F2 (Brightness): %.0f Hz", "F2 (Helligkeit): %.0f Hz", "F2 (Brillo): %.0f Hz", "F2 (Clarté) : %.0f Hz",
        "F2 (Brillantezza): %.0f Hz", "F2 (Brilho): %.0f Hz", "F2 (Helderheid): %.0f Hz", "F2 (Jasność): %.0f Hz",
        "F2 (Яркость): %.0f Hz", "F2 (明るさ): %.0f Hz", "F2 (明亮度): %.0f Hz", "F2 (밝기): %.0f Hz",
        "F2 (Parlaklık): %.0f Hz", "F2 (Яскравість): %.0f Hz", "F2 (Ljushet): %.0f Hz", "F2 (Kecerahan): %.0f Hz"
    },
    [X_AND_HIST_FRAMES_FMT] = {
        "Frames: %d (%.1f%%)", "Frames: %d (%.1f%%)", "Marcos: %d (%.1f%%)", "Trames : %d (%.1f%%)",
        "Fotogrammi: %d (%.1f%%)", "Quadros: %d (%.1f%%)", "Frames: %d (%.1f%%)", "Ramki: %d (%.1f%%)",
        "Кадры: %d (%.1f%%)", "フレーム: %d (%.1f%%)", "帧数: %d (%.1f%%)", "프레임: %d (%.1f%%)",
        "Kare: %d (%%%.1f)", "Кадри: %d (%.1f%%)", "Ramar: %d (%.1f%%)", "Bingkai: %d (%.1f%%)"
    },
    [X_AND_RECORDING_NOTICE] = {
        "Recording Quality Alert", "Aufnahme-Hinweis", "Aviso de calidad", "Alerte qualité audio",
        "Avviso qualità audio", "Alerta de qualidade", "Opname-waarschuwing", "Uwaga dotycząca jakości",
        "Внимание к качеству записи", "録音品質の注意", "录音质量提示", "녹음 품질 알림",
        "Kayıt Kalitesi Uyarısı", "Попередження про якість запису", "Kvalitetsnotis för inspelning", "Peringatan Kualitas Rekaman"
    },
    [X_AND_MODE_SWITCHED_TOAST] = {
        "Explanation style:", "Erklärungs-Stil:", "Estilo de explicación:", "Style d'explication :",
        "Stile spiegazione:", "Estilo de explicação:", "Uitlegstijl:", "Styl opisu:",
        "Стиль пояснений:", "解説モード:", "解析模式:", "설명 방식:",
        "Açıklama stili:", "Стиль пояснень:", "Förklaringsstil:", "Gaya penjelasan:"
    },
    [X_AND_BOOST_STATUS] = {
        "WAV Boost", "WAV-Boost", "Realce WAV", "Boost WAV",
        "Boost WAV", "Reforço WAV", "WAV-boost", "Wzmocn. WAV",
        "Усиление WAV", "WAV音量ブースト", "WAV 增益", "WAV 증폭",
        "WAV Güçlendirme", "Підсилення WAV", "WAV-förstärkn.", "Penguat WAV"
    },
    [X_AND_LIVE_PITCH_LABEL] = {
        "Live Pitch", "Live-Tonhöhe", "Tono en vivo", "Hauteur direct",
        "Tono live", "Tom ao vivo", "Live toonhoogte", "Ton na żywo",
        "Тон (F0)", "現在ピッチ", "实时音高", "실시간 음높이",
        "Canlı Perde", "Живий тон", "Livetonhöjd", "Nada Langsung"
    },
    [X_AND_LIVE_VTL_LABEL] = {
        "Live Resonance", "Live-Resonanz", "Resonancia", "Résonance",
        "Risonanza", "Ressonância", "Resonantie", "Rezonans",
        "Резонанс", "共鳴サイズ", "实时共鸣", "실시간 공명",
        "Canlı Rezonans", "Резонанс", "Liveresonans", "Resonansi"
    },
    [X_AND_ONBOARDING_TITLE] = {
        "Choose Your Identity & Voice Goal", "Identität & Stimmziel wählen", "Elige tu identidad y objetivo vocal", "Choisissez votre identité et objectif vocal",
        "Scegli la tua identità e obiettivo vocale", "Escolha sua identidade e objetivo vocal", "Kies je identiteit en stemdoel", "Wybierz tożsamość i cel głosowy",
        "Выберите идентичность и цель голоса", "アイデンティティと声の目標を選択", "选择您的身份认同与声音目标", "정체성 및 음성 목표 선택",
        "Kimliğinizi ve Ses Hedefinizi Seçin", "Оберіть свою ідентичність і мету голосу", "Välj din identitet och ditt röstmål", "Pilih Identitas & Target Suara Anda"
    },
    [X_AND_ONBOARDING_SUBTITLE] = {
        "Stored privately on this device to tailor coaching targets and practice drills. Change anytime.", "Lokal auf diesem Gerät gespeichert, um Coaching-Ziele und Übungen anzupassen. Jederzeit änderbar.", "Se guarda localmente para personalizar objetivos de entrenamiento y ejercicios. Cambiable en cualquier momento.", "Enregistré localement pour adapter les objectifs de coaching et les exercices. Modifiable à tout moment.",
        "Salvato localmente per personalizzare obiettivi e esercizi di coaching. Modificabile in qualsiasi momento.", "Salvo localmente para personalizar metas e exercícios de treinamento. Alterável a qualquer momento.", "Lokaal opgeslagen om coachingdoelen en oefeningen op maat te maken. Altijd aanpasbaar.", "Przechowywane lokalnie, aby dopasować cele treningowe i ćwiczenia. Można zmienić w dowolnym momencie.",
        "Хранится локально для настройки целей и упражнений. Можно изменить в любое время.", "コーチング目標と練習ドリルを調整するため端末内にのみ保存されます。いつでも変更できます。", "仅保存在本机，用于定制专属发声目标与训练项目，随时可更改。", "코칭 목표와 연습 훈련을 맞춤 설정하기 위해 기기 내부에만 저장되며 언제든 변경할 수 있습니다.",
        "Koçluk hedeflerini ve egzersizleri uyarlamak için yalnızca bu cihazda saklanır. İstediğiniz zaman değiştirebilirsiniz.", "Зберігається лише на цьому пристрої для підбору цілей та вправ. Можна змінити будь-коли.", "Sparas privat på enheten för att anpassa coachningsmål och övningar. Kan ändras när som helst.", "Disimpan secara pribadi di perangkat ini untuk menyesuaikan target latihan. Dapat diubah kapan saja."
    },
    [X_AND_IDENTITY_FEMALE_SHORT] = {
        "Female", "Weiblich", "Femenino", "Féminin",
        "Femminile", "Feminino", "Vrouwelijk", "Kobieta",
        "Женский", "女性", "女性", "여성",
        "Kadın", "Жіночий", "Kvinnlig", "Perempuan"
    },
    [X_AND_IDENTITY_FEMALE_DESC] = {
        "Brighter resonance, lifted F1/F2 vowel brightness, and higher conversational pitch range", "Hellere Resonanz, angehobene Vokal-Brillanz (F1/F2) und höhere Sprechstimmlage", "Resonancia más brillante, mayor brillo vocálico F1/F2 y rango tonal conversacional alto", "Résonance plus claire, brillance vocalique F1/F2 accrue et registre conversationnel haut",
        "Risonanza più brillante, chiarezza vocalica F1/F2 e registro conversazionale acuto", "Ressonância mais brilhante, clareza vocálica F1/F2 e faixa tonal conversacional alta", "Heldere resonantie, verlichte F1/F2-klinkerhelderheid en hoger spreekbereik", "Jaśniejszy rezonans, podniesiona barwa F1/F2 i wyższy rejestr konwersacyjny",
        "Более светлый резонанс, высокая яркость гласных F1/F2 и высокий речевой диапазон", "明るい共鳴、高めのF1/F2母音の響き、および高めの会話ピッチ域を目標にします", "更明亮的共鸣、更高的 F1/F2 元音明亮度与偏高的日常说话音域", "더 밝은 공명, 높은 F1/F2 모음 밝기 및 높은 일상 대화 음역대",
        "Daha parlak rezonans, yükseltilmiş F1/F2 ünlü parlaklığı ve daha tiz konuşma perdesi", "Світліший резонанс, вища яскравість голосних F1/F2 та вищий розмовний діапазон", "Ljusare resonans, lyft F1/F2-vokalklang och högre samtalsregister", "Resonansi lebih cerah, kecerahan vokal F1/F2 lebih tinggi, dan rentang nada bicara tinggi"
    },
    [X_AND_IDENTITY_MALE_SHORT] = {
        "Male", "Männlich", "Masculino", "Masculin",
        "Maschile", "Masculino", "Mannelijk", "Mężczyzna",
        "Мужской", "男性", "男性", "남성",
        "Erkek", "Чоловічий", "Manlig", "Laki-laki"
    },
    [X_AND_IDENTITY_MALE_DESC] = {
        "Warmer chest-grounded resonance, fuller lower formants, and grounded low pitch register", "Wärmere Brustresonanz, tiefere Formanten und ruhigere tiefe Sprechstimmlage", "Resonancia más cálida de pecho, formantes más graves y registro tonal bajo", "Résonance thoracique plus chaude, formants plus graves et registre vocal grave",
        "Risonanza di petto più calda, formanti più profondi e registro grave stabile", "Ressonância peitoral mais encorpada, formantes graves e registro vocal baixo", "Warmere borstresonantie, lagere formanten en stabiel laag stemregister", "Cieplejszy rezonans piersiowy, niższe formanty i spokojniejszy niski rejestr",
        "Более тёплый грудной резонанс, низкие форманты и глубокий речевой регистр", "温かみのある胸声共鳴、低めのフォルマント、落ち着いた低音域を目標にします", "温暖浑厚的胸腔共鸣、更饱满的低频共振峰与沉稳的低音区", "따뜻하고 안정된 흉성 공명, 풍부한 저역 포먼트 및 차분한 저음역대",
        "Daha sıcak göğüs rezonansı, dolgun alt formantlar ve dengeli pes konuşma perdesi", "Тепліший грудний резонанс, глибші нижні форманти та стійкий низький регістр", "Varmare bröstresonans, fylligare lägre formanter och stabilt lågt röstläge", "Resonansi dada lebih hangat, forman rendah penuh, dan register nada bicara rendah"
    },
    [X_AND_IDENTITY_NONBINARY_SHORT] = {
        "Nonbinary", "Non-binär", "No binario", "Non-binaire",
        "Non binario", "Não binário", "Non-binair", "Niebinarna",
        "Небинарный", "ノンバイナリー", "非二元", "논바이너리",
        "Non-binary", "Небінарний", "Icke-binär", "Nonbiner"
    },
    [X_AND_IDENTITY_NONBINARY_DESC] = {
        "Balanced neutral resonance and flexible center/overlap conversational pitch register", "Ausgewogene neutrale Resonanz und flexibler mittlerer Stimmbereich", "Resonancia neutra equilibrada y registro conversacional central flexible", "Résonance neutre équilibrée et registre vocal central flexible",
        "Risonanza neutra bilanciata e registro conversazionale centrale flessibile", "Ressonância neutra equilibrada e registro vocal central flexível", "Gebalanceerde neutrale resonantie en flexibel midden-stemregister", "Zrównoważony neutralny rezonans i elastyczny rejestr środkowy",
        "Сбалансированный нейтральный резонанс и гибкий средний диапазон", "バランスの取れた中性的共鳴と柔軟な中間ピッチ域を目標にします", "均衡中性的声道共鸣与灵活自然的中性重叠对话音域", "균형 잡힌 중성적 공명과 유연한 중간 대화 음역대",
        "Dengeli nötr rezonans ve esnek orta geçişli konuşma perdesi aralığı", "Збалансований нейтральний резонанс і гнучкий середній розмовний діапазон", "Balanserad neutral resonans och flexibelt mellersta samtalsregister", "Resonansi netral seimbang dan rentang nada bicara tengah yang fleksibel"
    },
    [X_AND_VOICE_GOAL_LABEL] = {
        "Voice Goal", "Stimmziel", "Objetivo vocal", "Objectif vocal",
        "Obiettivo vocale", "Objetivo vocal", "Stemdoel", "Cel głosowy",
        "Цель голоса", "音声目標", "声音目标", "음성 목표",
        "Ses Hedefi", "Мета голосу", "Röstmål", "Target Suara"
    },
    [X_AND_VOICE_IDENTITY_TITLE] = {
        "Voice Identity / Goal", "Stimm-Identität / Ziel", "Identidad / Objetivo vocal", "Identité / Objectif vocal",
        "Identità / Obiettivo vocale", "Identidade / Objetivo vocal", "Stemidentiteit / Doel", "Tożsamość / Cel głosowy",
        "Идентичность / Цель", "声のアイデンティティ / 目標", "声音身份 / 目标", "음성 정체성 / 목표",
        "Ses Kimliği / Hedefi", "Ідентичність / Мета голосу", "Röstidentitet / Mål", "Identitas / Target Suara"
    },
    [X_AND_NOISE_FILTER_LABEL] = {
        "Noise Filter", "Rauschfilter", "Filtro de ruido", "Filtre anti-bruit",
        "Filtro antirumore", "Filtro de ruído", "Ruisfilter", "Filtr szumu",
        "Фильтр шума", "ノイズフィルター", "降噪滤波", "노이즈 필터",
        "Gürültü Filtresi", "Фільтр шуму", "Brusfilter", "Filter Derau"
    },
    [X_AND_NOISE_REDUCED_BADGE] = {
        "Background noise filter applied to reduce steady hum/hiss while preserving speech clarity.", "Hintergrundrauschfilter angewandt, um gleichmäßiges Brummen/Rauschen bei erhaltener Sprachklarheit zu reduzieren.", "Se aplicó un filtro de ruido de fondo para reducir zumbidos y siseos constantes manteniendo la claridad de la voz.", "Filtre de bruit de fond appliqué pour réduire le bourdonnement/souffle continu tout en préservant la clarté vocale.",
        "Filtro antirumore applicato per ridurre ronzii e fruscii costanti preservando la chiarezza della voce.", "Filtro de ruído de fundo aplicado para reduzir zumbidos e chiados constantes mantendo a clareza da fala.", "Achtergrondruisfilter toegepast om constante brom/ruis te verminderen met behoud van spraakhelderheid.", "Zastosowano filtr szumu tła, aby zredukować stałe buczenie i syczenie przy zachowaniu wyrazistości mowy.",
        "Применён фильтр фонового шума для подавления постоянного гула и шипения с сохранением разборчивости речи.", "音声の明瞭さを保ちながら定常的なハム音やサーというノイズを抑えるため、背景ノイズフィルターを適用しました。", "已应用背景降噪滤波，在保留语音清晰度的同时抑制持续底噪与电流声。", "음성 선명도를 유지하면서 일정한 배경 험/히스 노이즈를 줄이기 위해 소음 필터가 적용되었습니다.",
        "Konuşma netliğini korurken sabit uğultu ve tıslamayı azaltmak için arka plan gürültü filtresi uygulandı.", "Застосовано фільтр фонового шуму для зменшення постійного гулу й шипіння зі збереженням чіткості мовлення.", "Bakgrundsbrusfilter har använts för att dämpa jämnt brum och brus med bibehållen talklarhet.", "Filter derau latar diterapkan untuk meredam dengung/desis konstan sambil menjaga kejernihan suara."
    },
    [X_AND_TAKE_PILL_FMT] = {
        "Take %d/%d", "Aufnahme %d/%d", "Toma %d/%d", "Prise %d/%d",
        "Prova %d/%d", "Tomada %d/%d", "Opname %d/%d", "Próba %d/%d",
        "Дубль %d/%d", "テイク %d/%d", "第 %d/%d 次", "테이크 %d/%d",
        "Kayıt %d/%d", "Дубль %d/%d", "Tagning %d/%d", "Rekaman %d/%d"
    },
    [X_AND_BASELINE_TAKE_BADGE] = {
        "Baseline (#1)", "Basiswert (#1)", "Referencia (#1)", "Référence (#1)",
        "Riferimento (#1)", "Base (#1)", "Basis (#1)", "Baza (#1)",
        "База (#1)", "基準 (#1)", "基准 (#1)", "기준 (#1)",
        "Temel (#1)", "База (#1)", "Baslinje (#1)", "Dasar (#1)"
    },
    [X_AND_VS_PREV_TAKE_FMT] = {
        "vs #%d", "ggü. #%d", "vs. #%d", "vs #%d",
        "vs #%d", "vs. #%d", "t.o.v. #%d", "wzgl. #%d",
        "к #%d", "#%d比", "对比#%d", "#%d 대비",
        "#%d göre", "до #%d", "mot #%d", "thd. #%d"
    },
    [X_AND_ARCHIVED_TAKE_HINT] = {
        "Viewing earlier take", "Frühere Aufnahme", "Toma anterior", "Prise précédente",
        "Prova precedente", "Tomada anterior", "Eerdere opname", "Wcześniejsza próba",
        "Прошлый дубль", "過去のテイク", "查看早期记录", "이전 테이크",
        "Önceki kayıt", "Попередній дубль", "Tidigare tagning", "Rekaman awal"
    },
    [X_AND_LATEST_TAKE_BTN] = {
        "Latest ›", "Aktuell ›", "Última ›", "Récente ›",
        "Ultima ›", "Recente ›", "Nieuwste ›", "Ostatnia ›",
        "Текущий ›", "最新 ›", "最新 ›", "최신 ›",
        "Son ›", "Поточний ›", "Senaste ›", "Terbaru ›"
    },
    [X_AND_LIVE_TARGET_BAND_FMT] = {
        "Target: %s Hz", "Ziel: %s Hz", "Meta: %s Hz", "Cible : %s Hz",
        "Obiettivo: %s Hz", "Meta: %s Hz", "Doel: %s Hz", "Cel: %s Hz",
        "Цель: %s Гц", "目標: %s Hz", "目标: %s Hz", "목표: %s Hz",
        "Hedef: %s Hz", "Ціль: %s Гц", "Mål: %s Hz", "Sasaran: %s Hz"
    },
    [X_AND_LIVE_IN_TARGET_BADGE] = {
        "In Target ✓", "Im Ziel ✓", "En meta ✓", "Dans la cible ✓",
        "In target ✓", "Na meta ✓", "In doel ✓", "W celu ✓",
        "В цели ✓", "目標内 ✓", "达标 ✓", "목표 도달 ✓",
        "Hedefte ✓", "У цілі ✓", "I mål ✓", "Sesuai ✓"
    },
    [X_AND_MED_SHORT] = {
        "Med", "Med", "Med", "Méd",
        "Med", "Med", "Med", "Med",
        "Мед", "中央", "中位", "중앙",
        "Med", "Мед", "Med", "Med"
    },
    [X_AND_ERR_MIC_INIT] = {
        "Microphone initialization failed. Check permission and device audio.", "Mikrofon-Initialisierung fehlgeschlagen. Bitte Berechtigung und Audio prüfen.", "Error al iniciar el micrófono. Revisa los permisos y el audio del dispositivo.", "Échec d'initialisation du micro. Vérifiez l'autorisation et l'audio.",
        "Inizializzazione microfono non riuscita. Controlla permessi e audio.", "Falha ao iniciar o microfone. Verifique a permissão e o áudio do aparelho.", "Microfooninitialisatie mislukt. Controleer toestemming en apparaatgeluid.", "Błąd inicjalizacji mikrofonu. Sprawdź uprawnienia i dźwięk urządzenia.",
        "Ошибка инициализации микрофона. Проверьте разрешение и звук устройства.", "マイクの初期化に失敗しました。権限と端末の音声設定を確認してください。", "麦克风初始化失败，请检查录音权限与设备音频状态。", "마이크 초기화에 실패했습니다. 권한 및 기기 오디오 상태를 확인하세요.",
        "Mikrofon başlatılamadı. İzinleri ve cihaz ses ayarlarını kontrol edin.", "Не вдалося ініціалізувати мікрофон. Перевірте дозвіл і звук пристрою.", "Mikrofoninitiering misslyckades. Kontrollera behörighet och enhetsljud.", "Inisialisasi mikrofon gagal. Periksa izin dan audio perangkat."
    },
    [X_AND_ERR_MIC_START] = {
        "Microphone failed to start recording.", "Mikrofonaufnahme konnte nicht gestartet werden.", "El micrófono no pudo iniciar la grabación.", "Le microphone n'a pas pu démarrer l'enregistrement.",
        "Il microfono non è riuscito ad avviare la registrazione.", "O microfone não conseguiu iniciar a gravação.", "Microfoon kon de opname niet starten.", "Mikrofon nie mógł rozpocząć nagrywania.",
        "Не удалось запустить запись с микрофона.", "マイクの録音を開始できませんでした。", "麦克风无法开始录音，请检查是否被其他应用占用。", "마이크 녹음을 시작할 수 없습니다.",
        "Mikrofon kaydı başlatamadı.", "Мікрофон не зміг розпочати запис.", "Mikrofonen kunde inte starta inspelningen.", "Mikrofon gagal memulai perekaman."
    },
    [X_AND_ERR_MIC_READ_FMT] = {
        "Microphone read interrupted (code %d).", "Mikrofon-Lesefehler (Code %d).", "Lectura del micrófono interrumpida (código %d).", "Lecture du micro interrompue (code %d).",
        "Lettura microfono interrotta (codice %d).", "Leitura do microfone interrompida (código %d).", "Microfoonlezing onderbroken (code %d).", "Przerwano odczyt mikrofonu (kod %d).",
        "Чтение с микрофона прервано (код %d).", "マイクの読み取りが中断されました (コード %d)。", "麦克风读取中断 (错误码 %d)。", "마이크 읽기가 중단되었습니다 (코드 %d).",
        "Mikrofon okuması kesildi (kod %d).", "Читання з мікрофона перервано (код %d).", "Mikrofonläsning avbröts (kod %d).", "Pembacaan mikrofon terputus (kode %d)."
    },
    [X_AND_ERR_NO_PICKER] = {
        "No file picker available on this device.", "Keine Dateiauswahl auf diesem Gerät verfügbar.", "No hay selector de archivos disponible en este dispositivo.", "Aucun sélecteur de fichiers disponible sur cet appareil.",
        "Nessun selettore di file disponibile su questo dispositivo.", "Nenhum seletor de arquivos disponível neste dispositivo.", "Geen bestandskiezer beschikbaar op dit apparaat.", "Brak przeglądarki plików na tym urządzeniu.",
        "На устройстве не найден проводник для выбора файлов.", "この端末にはファイル選択アプリがありません。", "当前设备未找到可用的文件选择器。", "이 기기에서 사용할 수 있는 파일 선택기가 없습니다.",
        "Bu cihazda kullanılabilir dosya seçici bulunamadı.", "На цьому пристрої немає доступного вибору файлів.", "Ingen filväljare är tillgänglig på den här enheten.", "Tidak ada pemilih file yang tersedia di perangkat ini."
    },
    [X_AND_ERR_DECODE_SHORT] = {
        "Decoded audio is empty or too short.", "Dekodiertes Audio ist leer oder zu kurz.", "El audio decodificado está vacío o es demasiado corto.", "L'audio décodé est vide ou trop court.",
        "L'audio decodificato è vuoto o troppo breve.", "O áudio decodificado está vazio ou é muito curto.", "Gedecodeerde audio is leeg of te kort.", "Zdekodowane audio jest puste lub za krótkie.",
        "Декодированное аудио пустое или слишком короткое.", "デコードされた音声が空か短すぎます。", "解码后的音频为空或时长过短。", "디코딩된 오디오가 비어 있거나 너무 짧습니다.",
        "Çözümlenen ses boş veya çok kısa.", "Декодоване аудіо порожнє або занадто коротке.", "Avkodat ljud är tomt eller för kort.", "Audio yang didekode kosong atau terlalu pendek."
    },
};

static inline const char *vga_ext_str(int lang_idx, int key) {
    if (key < 0 || key >= (int)X_EXT_COUNT) return "";
    if (lang_idx < 0 || lang_idx >= VGA_EXT_MAX_LANGS) lang_idx = 0;
    const char *s = VGA_EXT_STRS[key][lang_idx];
    return (s && s[0]) ? s : VGA_EXT_STRS[key][0];
}

static inline const char *vga_desk_str(int lang_idx, int ds_key) {
    return vga_ext_str(lang_idx, ds_key);
}

static inline const char *vga_det_key_str(int lang_idx, int row_idx) {
    if (row_idx < 0 || row_idx >= 14) return "";
    return vga_ext_str(lang_idx, (int)X_DET_KEY_0 + row_idx);
}

#endif /* VGA_I18N_EXT_H */
