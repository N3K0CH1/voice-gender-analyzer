#ifndef VGA_I18N_H
#define VGA_I18N_H

#include <string.h>

#define VGA_NUM_LANGS 10
#define VGA_APP_VERSION "v1.3.0"

static const char *const VGA_LANG_CODES[VGA_NUM_LANGS] = {
    "en", "de", "es", "fr", "it", "pt", "nl", "pl", "ru", "ja"
};

static const char *const VGA_LANG_NAMES[VGA_NUM_LANGS] = {
    "English", "Deutsch", "Español", "Français", "Italiano",
    "Português", "Nederlands", "Polski", "Русский", "日本語"
};

static inline int vga_lang_idx(const char *lang) {
    if (!lang || !lang[0]) return 0;
    for (int i = 0; i < VGA_NUM_LANGS; ++i) {
        if (strcmp(lang, VGA_LANG_CODES[i]) == 0) return i;
    }
    return 0;
}

/* Order of languages in every table row:
   [0] en  [1] de  [2] es  [3] fr  [4] it  [5] pt  [6] nl  [7] pl  [8] ru  [9] ja */

enum VgaUiKey {
    U_APP_TITLE = 0,
    U_OPEN_AUDIO,
    U_LIVE_RECORD,
    U_EXPORT_MD,
    U_EXPORT_JSON,
    U_TAB_OVERVIEW,
    U_TAB_COACHING,
    U_TAB_PITCH,
    U_TAB_FORMANTS,
    U_TAB_DETAILS,
    U_WELCOME_DESC,
    U_CHOOSE_FILE,
    U_RECORD_LIVE,
    U_ANALYZING,
    U_LIVE_TITLE,
    U_PROMPT_MODE,
    U_FEMALE_LIKELIHOOD,
    U_MALE_LIKELIHOOD,
    U_ELAPSED_WORD,
    U_VOICED_WORD,
    U_INPUT_WORD,
    U_AUTOSTOP_FMT,
    U_LISTENING,
    U_LIVE_WAIT,
    U_START_REC,
    U_STOP_REEVAL,
    U_BACK,
    U_CHART_LIVE_F0,
    U_CHART_LIVE_PROB,
    U_BAND_F,
    U_BAND_N,
    U_BAND_M,
    U_NO_MIC,
    U_SHORT_REC,
    U_GAUGE_L,
    U_GAUGE_M,
    U_GAUGE_R,
    U_SUMMARY_TITLE,
    U_COACH_CALLOUT,
    U_OPEN_COACHING,
    U_RADAR_TITLE,
    U_RADAR_SUB_F,
    U_RADAR_SUB_M,
    U_RADAR_SUB_NB,
    U_AX_PITCH,
    U_AX_VTL,
    U_AX_VOWEL,
    U_AX_SOFT,
    U_AX_SIB,
    U_MEASURED,
    U_TYP_RANGE,
    U_WEIGHT,
    U_LEANS_F,
    U_LEANS_M,
    U_NEUTRAL_OV,
    U_NOT_MEASURED,
    U_FEMALE_W,
    U_MALE_W,
    U_NEUTRAL_W,
    U_OBS_TITLE,
    U_OBS_CLEAN,
    U_COACH_TITLE,
    U_COACH_DESC,
    U_ID_F,
    U_ID_M,
    U_ID_NB,
    U_HIDE_TIPS,
    U_LOCKED_MSG,
    U_GOAL_F,
    U_GOAL_M,
    U_GOAL_NB,
    U_DRILL_LBL,
    U_PRACTICE_LIVE,
    U_PRIO_HIGH,
    U_PRIO_MED,
    U_PRIO_STR,
    U_CHART_PITCH_T,
    U_YOUR_MEDIAN,
    U_CHART_HIST,
    U_TYP_MALE,
    U_TYP_FEMALE,
    U_CHART_VOWEL,
    U_F2_AXIS,
    U_CHART_RES,
    U_VTL_SUB,
    U_YOU_WORD,
    U_COPY_REPORT,
    U_COPIED,
    U_DET_SEC1,
    U_DET_SEC2,
    U_DET_SEC3,
    U_DET_NOSEG,
    U_COL_WIN,
    U_COL_F0,
    U_COL_HNR,
    U_COL_FMT,
    U_COL_LOCF,
    U_NA,
    U_ACTIVE,
    U_LIMITED,
    U_SET_TITLE,
    U_SET_GRP1,
    U_SET_LANG,
    U_SET_THEME,
    U_SET_DARK,
    U_SET_LIGHT,
    U_SET_EXPL,
    U_EXPL_COMB,
    U_EXPL_BEG,
    U_EXPL_EXP,
    U_SET_GRP2,
    U_SET_MIC,
    U_SET_OUT,
    U_SET_BOOST,
    U_SET_REFR,
    U_REFR_BTN,
    U_SET_GRP3,
    U_SET_AUTO,
    U_MANUAL,
    U_SET_GATE,
    U_SET_GATE_SUB,
    U_GATE_0,
    U_GATE_1,
    U_GATE_2,
    U_SYS_DEF,
    U_HELP_TITLE,
    U_AUTHOR_BADGE,
    U_HELP_ABOUT,
    U_HELP_APP_K,
    U_HELP_VER_K,
    U_HELP_AUTH_K,
    U_HELP_ENG_K,
    U_HELP_ENG_V,
    U_HELP_GUIDE,
    U_G1_T,
    U_G1_S,
    U_G2_T,
    U_G2_S,
    U_G3_T,
    U_G3_S,
    U_CLOSE,
    U_EXPORT_BTN,
    U_EXP_AUDIO_T,
    U_EXP_AUDIO_S,
    U_EXP_IMG_T,
    U_EXP_IMG_S,
    U_EXP_TXT_T,
    U_EXP_TXT_S,
    U_EXP_JSON_T,
    U_EXP_JSON_S,
    U_TOAST_SAVED_AUD,
    U_TOAST_SAVED_IMG,
    U_TOAST_SAVED_TXT,
    U_TOAST_SAVED_JSON,
    U_TOAST_SAVE_ERR,
    U_TOAST_NEED_AUDIO,
    U_TOAST_REANALYZING,
    U_HINT_SHORTCUTS,
    U_RPT_DATE,
    U_RPT_FOOTER,
    U_SET_SCALE,
    U_KEY_COUNT
};

static const char *const VGA_UI_STRS[U_KEY_COUNT][VGA_NUM_LANGS] = {
    [U_APP_TITLE] = {
        "Voice Gender & Acoustic Analyzer", "Stimm- & Geschlechtsanalyse", "Analizador Acústico y de Género Vocal",
        "Analyseur Vocal & Acoustique", "Analizzatore Vocale & Acustico", "Analisador Vocal e Acústico",
        "Stem- & Akoestische Analyser", "Analizator Akustyczny Głosu", "Акустический анализатор голоса", "音声・声質ジェンダー解析"
    },
    [U_OPEN_AUDIO] = {
        "Open Audio", "Audio öffnen", "Abrir audio", "Ouvrir audio", "Apri audio",
        "Abrir áudio", "Audio openen", "Otwórz audio", "Открыть аудио", "音声を開く"
    },
    [U_LIVE_RECORD] = {
        "Live Record", "Live-Aufnahme", "Grabación en vivo", "Enregistrement live", "Registra live",
        "Gravar ao vivo", "Live opnemen", "Nagrywaj na żywo", "Запись с микрофона", "ライブ録音"
    },
    [U_EXPORT_MD] = {
        "Export MD", "MD exportieren", "Exportar MD", "Exporter MD", "Esporta MD",
        "Exportar MD", "Exporteer MD", "Eksportuj MD", "Экспорт MD", "MD出力"
    },
    [U_EXPORT_JSON] = {
        "Export JSON", "JSON exportieren", "Exportar JSON", "Exporter JSON", "Esporta JSON",
        "Exportar JSON", "Exporteer JSON", "Eksportuj JSON", "Экспорт JSON", "JSON出力"
    },
    [U_TAB_OVERVIEW] = {
        "Overview", "Übersicht", "Resumen", "Aperçu", "Panoramica",
        "Visão geral", "Overzicht", "Przegląd", "Обзор", "概要"
    },
    [U_TAB_COACHING] = {
        "Voice Coach", "Stimm-Coach", "Entrenador", "Coach vocal", "Voice Coach",
        "Treinador", "Stemcoach", "Trener głosu", "Тренер", "コーチ"
    },
    [U_TAB_PITCH] = {
        "Pitch & Trend", "Tonhöhe", "Tono y curva", "Hauteur", "Tono e curva",
        "Tom e curva", "Toonhoogte", "Wysokość tonu", "Тон и график", "音高推移"
    },
    [U_TAB_FORMANTS] = {
        "Resonance", "Resonanz", "Resonancia", "Résonance", "Risonanza",
        "Ressonância", "Resonantie", "Rezonans", "Резонанс", "共鳴・声道"
    },
    [U_TAB_DETAILS] = {
        "Details", "Details", "Detalles", "Détails", "Dettagli",
        "Detalhes", "Details", "Szczegóły", "Детали", "詳細"
    },
    [U_WELCOME_DESC] = {
        "Drop an audio or video file here, open a file from disk, or record your voice live with your microphone.\nThe app evaluates five natural voice traits — pitch, vocal tract size, vowel clarity, voice softness, and 'S' sound sharpness — and gives both beginner-friendly explanations and exact acoustic analytics.",
        "Ziehe eine Audio- oder Videodatei hierher, wähle eine Datei aus oder nimm deine Stimme live über das Mikrofon auf.\nDas Programm misst fünf natürliche Stimm-Merkmale — Tonhöhe, Stimmtrakt-Größe, Vokalfarbe, Stimmweichheit und S-Laut-Schärfe — und erklärt jedes Ergebnis leicht verständlich sowie technisch präzise.",
        "Arrastra un archivo de audio o vídeo aquí, abre uno desde tu disco o graba tu voz en vivo.\nLa aplicación evalúa cinco rasgos vocales naturales (tono, tamaño del tracto vocal, claridad vocálica, suavidad y agudeza de la 'S') con explicaciones claras y métricas exactas.",
        "Glissez un fichier audio ou vidéo ici, ouvrez un fichier ou enregistrez votre voix en direct.\nL'application évalue cinq traits vocaux naturels (hauteur, taille du conduit vocal, clarté des voyelles, douceur et netteté du 'S') avec des explications simples et des mesures précises.",
        "Trascina qui un file audio o video, aprine uno dal disco o registra dal vivo con il microfono.\nL'app valuta cinque tratti vocali naturali (tono, lunghezza del tratto vocale, chiarezza delle vocali, morbidezza e brillantezza della 'S') con spiegazioni semplici e dati precisi.",
        "Arraste um arquivo de áudio ou vídeo aqui, abra do disco ou grave sua voz ao vivo.\nO app avalia cinco traços vocais naturais (tom, tamanho do trato vocal, clareza das vogais, suavidade e nitidez do 'S') com explicações simples e métricas exatas.",
        "Sleep een audio- of videobestand hierheen, open een bestand of neem uw stem live op via de microfoon.\nDe app meet vijf natuurlijke stemkenmerken (toonhoogte, grootte van het spraakkanaal, klinkerhelderheid, zachtheid en 'S'-scherpte) met begrijpelijke uitleg en exacte metingen.",
        "Upuść plik audio lub wideo tutaj, otwórz go z dysku albo nagraj swój głos na żywo.\nAplikacja ocenia pięć cech głosu (wysokość tonu, wielkość traktu głosowego, barwę samogłosek, miękkość i ostrość głoski 'S'), łącząc proste wyjaśnienia z dokładną analizą.",
        "Перетащите аудио- или видеофайл сюда, выберите файл на диске или запишите голос с микрофона.\nПриложение оценивает пять параметров голоса (высота тона, размер речевого тракта, гласные, мягкость смыкания и резкость «С») с понятными пояснениями и точными метриками.",
        "音声・動画ファイルをドロップするか、ファイルを選択、またはマイクでライブ録音してください。\n声の基本周波数・声道サイズ・母音の明るさ・声の柔らかさ・サ行の鋭さの5指標を解析し、初心者向けの解説と詳細な音響データを表示します。"
    },
    [U_CHOOSE_FILE] = {
        "Choose Audio File…", "Audiodatei auswählen…", "Elegir archivo…", "Choisir un fichier…", "Scegli file audio…",
        "Escolher arquivo…", "Kies audiobestand…", "Wybierz plik audio…", "Выбрать аудиофайл…", "音声ファイルを選択…"
    },
    [U_RECORD_LIVE] = {
        "Record Live Microphone", "Live über Mikrofon aufnehmen", "Grabar con micrófono", "Enregistrer au micro", "Registra con microfono",
        "Gravar no microfone", "Live opnemen (microfoon)", "Nagraj z mikrofonu", "Запись с микрофона", "マイクでライブ録音"
    },
    [U_ANALYZING] = {
        "Decoding and analyzing audio…", "Dekodiere & analysiere Audiodatei…", "Decodificando y analizando…",
        "Décodage et analyse en cours…", "Decodifica e analisi in corso…", "Decodificando e analisando…",
        "Audio decoderen en analyseren…", "Dekodowanie i analiza audio…", "Декодирование и анализ…", "音声をデコード・解析中…"
    },
    [U_LIVE_TITLE] = {
        "Live Microphone Voice Analyzer", "Live-Mikrofon-Analyse", "Analizador de micrófono en vivo",
        "Analyseur vocal en direct", "Analisi microfono in diretta", "Analisador de microfone ao vivo",
        "Live microfoon-analyse", "Analiza mikrofonu na żywo", "Анализ голоса в реальном времени", "ライブマイク音声解析"
    },
    [U_PROMPT_MODE] = {
        "Speaking Mode / Prompt", "Sprechmodus / Text", "Modo / Texto", "Mode / Texte", "Modalità / Testo",
        "Modo / Texto", "Spreekmodus / Tekst", "Tryb / Tekst", "Режим / Текст", "発話モード / 文章"
    },
    [U_FEMALE_LIKELIHOOD] = {
        "FEMALE LIKELIHOOD", "WAHRSCHEINLICHKEIT WEIBLICH", "PROBABILIDAD FEMENINA", "PROBABILITÉ FÉMININE", "PROBABILITÀ FEMMINILE",
        "PROBABILIDADE FEMININA", "VROUWELIJKE KANS", "PRAWDOP. ŻEŃSKIE", "ЖЕНСКИЙ ТЕМБР", "女性らしさ確率"
    },
    [U_MALE_LIKELIHOOD] = {
        "MALE LIKELIHOOD", "WAHRSCHEINLICHKEIT MÄNNLICH", "PROBABILIDAD MASCULINA", "PROBABILITÉ MASCULINE", "PROBABILITÀ MASCHILE",
        "PROBABILIDADE MASCULINA", "MANNELIJKE KANS", "PRAWDOP. MĘSKIE", "МУЖСКОЙ ТЕМБР", "男性らしさ確率"
    },
    [U_ELAPSED_WORD] = { "Elapsed", "Zeit", "Tiempo", "Écoulé", "Trascorso", "Tempo", "Tijd", "Czas", "Время", "経過" },
    [U_VOICED_WORD] = { "Voiced Speech", "Sprache", "Voz", "Voix", "Voce", "Fala", "Spraak", "Mowa", "Речь", "有声音" },
    [U_INPUT_WORD] = { "Input Device", "Eingabe", "Micrófono", "Micro", "Microfono", "Microfone", "Microfoon", "Mikrofon", "Микрофон", "入力" },
    [U_AUTOSTOP_FMT] = {
        "Listening… Auto-stop in %ds", "Hört zu… Auto-Stopp in %ds", "Escuchando… Fin automático en %ds",
        "Écoute… Arrêt auto dans %ds", "Ascolto… Stop automatico in %ds", "Ouvindo… Parada auto em %ds",
        "Luistert… Auto-stop over %ds", "Słucham… Auto-stop za %ds", "Слушаю… Авто-стоп через %ds", "録音中… あと %d秒で自動停止"
    },
    [U_LISTENING] = {
        "Listening… speak naturally into your microphone.", "Hört zu… bitte sprich deutlich ins Mikrofon.",
        "Escuchando… habla con naturalidad cerca del micrófono.", "Écoute… parlez naturellement dans le microphone.",
        "In ascolto… parla in modo naturale nel microfono.", "Ouvindo… fale naturalmente no microfone.",
        "Luistert… spreek natuurlijk in de microfoon.", "Słucham… mów naturalnie do mikrofonu.",
        "Идёт запись… говорите естественно в микрофон.", "録音中… 普段通りの声で話してください。"
    },
    [U_LIVE_WAIT] = {
        "Press Start Recording and speak naturally. Real-time graphs appear below.", "Klicke auf „Aufnahme starten“ und sprich ganz natürlich.",
        "Pulsa Iniciar grabación y habla con naturalidad. Los gráficos aparecerán abajo.", "Cliquez sur Démarrer et parlez naturellement. Les graphes s'affichent ci-dessous.",
        "Premi Avvia registrazione e parla naturalmente. I grafici appariranno sotto.", "Clique em Iniciar gravação e fale naturalmente. Os gráficos aparecem abaixo.",
        "Klik op Start opname en spreek natuurlijk. Live grafieken verschijnen onderaan.", "Kliknij Rozpocznij nagrywanie i mów naturalnie. Wykresy pojawią się niżej.",
        "Нажмите «Начать запись» и говорите естественно. Графики появятся ниже.", "「録音開始」を押して自然に話してください。下にリアルタイムグラフが表示されます。"
    },
    [U_START_REC] = {
        "Start Recording", "Aufnahme starten", "Iniciar grabación", "Démarrer", "Avvia registrazione",
        "Iniciar gravação", "Start opname", "Rozpocznij", "Начать запись", "録音開始"
    },
    [U_STOP_REEVAL] = {
        "Stop & Re-evaluate Full Recording", "Stoppen & vollständig auswerten", "Detener y evaluar todo",
        "Arrêter et tout analyser", "Ferma e analizza tutto", "Parar e avaliar tudo",
        "Stop & volledig analyseren", "Zatrzymaj i oceń nagranie", "Остановить и оценить", "停止して全体を精密解析"
    },
    [U_BACK] = { "Back", "Zurück", "Volver", "Retour", "Indietro", "Voltar", "Terug", "Wstecz", "Назад", "戻る" },
    [U_CHART_LIVE_F0] = {
        "Real-Time Voice Pitch (F0) — Last 12 Seconds", "Echtzeit-Tonhöhe (F0 in Hz) — Letzte 12 Sekunden",
        "Tono de voz en tiempo real (F0) — Últimos 12 s", "Hauteur vocale en temps réel (F0) — 12 dernières s",
        "Tono vocale in tempo reale (F0) — Ultimi 12 s", "Tom de voz em tempo real (F0) — Últimos 12 s",
        "Realtime toonhoogte (F0) — Laatste 12 s", "Wysokość głosu (F0) na żywo — Ostatnie 12 s",
        "Высота голоса в реальном времени (F0) — 12 с", "リアルタイム音高 (F0) — 直近12秒"
    },
    [U_CHART_LIVE_PROB] = {
        "Real-Time % Female vs. % Male Estimate", "Echtzeit-Bewertung (% Weiblich vs. % Männlich)",
        "Estimación en tiempo real (% Femenino vs. % Masculino)", "Estimation en temps réel (% Féminin vs. % Masculin)",
        "Stima in tempo reale (% Femminile vs. % Maschile)", "Estimativa em tempo real (% Feminino vs. % Masculino)",
        "Realtime schatting (% Vrouwelijk vs. % Mannelijk)", "Szacunek na żywo (% Żeński vs. % Męski)",
        "Оценка в реальном времени (% Женский / % Мужской)", "リアルタイム判定 (% 女性 / % 男性)"
    },
    [U_BAND_F] = {
        "Typical Female Pitch (175–260 Hz)", "Typisch weiblich (175–260 Hz)", "Tono femenino típico (175–260 Hz)",
        "Hauteur féminine typique (175–260 Hz)", "Tono femminile tipico (175–260 Hz)", "Tom feminino típico (175–260 Hz)",
        "Typisch vrouwelijk (175–260 Hz)", "Typowy głos żeński (175–260 Hz)", "Типичный женский (175–260 Гц)", "典型的な女性の音域 (175–260 Hz)"
    },
    [U_BAND_N] = {
        "Neutral Overlap (150–175 Hz)", "Übergangsbereich (150–175 Hz)", "Zona neutra (150–175 Hz)",
        "Zone neutre (150–175 Hz)", "Fascia neutra (150–175 Hz)", "Faixa neutra (150–175 Hz)",
        "Neutrale overlap (150–175 Hz)", "Strefa neutralna (150–175 Hz)", "Нейтральный диапазон (150–175 Гц)", "中性重複域 (150–175 Hz)"
    },
    [U_BAND_M] = {
        "Typical Male Pitch (85–150 Hz)", "Typisch männlich (85–150 Hz)", "Tono masculino típico (85–150 Hz)",
        "Hauteur masculine typique (85–150 Hz)", "Tono maschile tipico (85–150 Hz)", "Tom masculino típico (85–150 Hz)",
        "Typisch mannelijk (85–150 Hz)", "Typowy głos męski (85–150 Hz)", "Типичный мужской (85–150 Гц)", "典型的な男性の音域 (85–150 Hz)"
    },
    [U_NO_MIC] = {
        "No active microphone device found.", "Kein aktives Mikrofon gefunden.", "No se encontró ningún micrófono activo.",
        "Aucun microphone actif détecté.", "Nessun microfono attivo trovato.", "Nenhum microfone ativo encontrado.",
        "Geen actieve microfoon gevonden.", "Nie znaleziono aktywnego mikrofonu.", "Активный микрофон не найден.", "有効なマイクが見つかりません。"
    },
    [U_SHORT_REC] = {
        "Recording was too short or silent. Speak for at least 1–2 seconds.", "Aufnahme war zu kurz oder zu leise (min. 1–2s sprechen).",
        "Grabación demasiado corta o silenciosa (habla 1–2s).", "Enregistrement trop court ou silencieux (parlez 1–2s).",
        "Registrazione troppo breve o silenziosa (parla 1–2s).", "Gravação muito curta ou silenciosa (fale 1–2s).",
        "Opname te kort of te stil (spreek min. 1–2s).", "Nagranie za krótkie lub ciche (mów min. 1–2s).",
        "Запись слишком короткая или тихая (минимум 1–2 с).", "録音が短すぎるか無音です（1〜2秒以上話してください）。"
    },
    [U_GAUGE_L] = { "100% Female", "100% Weiblich", "100% Femenino", "100% Féminin", "100% Femminile", "100% Feminino", "100% Vrouwelijk", "100% Żeński", "100% Жен.", "100% 女性" },
    [U_GAUGE_M] = { "50% Balanced / Overlap", "50% Ausgeglichen", "50% Equilibrado", "50% Équilibré", "50% Bilanciato", "50% Equilibrado", "50% Neutraal", "50% Neutralny", "50% Нейтр.", "50% 中立域" },
    [U_GAUGE_R] = { "100% Male", "100% Männlich", "100% Masculino", "100% Masculin", "100% Maschile", "100% Masculino", "100% Mannelijk", "100% Męski", "100% Муж.", "100% 男性" },
    [U_SUMMARY_TITLE] = {
        "Quick Beginner Summary (At a Glance)", "Einfache Zusammenfassung auf einen Blick", "Resumen rápido para principiantes",
        "Résumé simple en un coup d'œil", "Riepilogo semplice a colpo d'occhio", "Resumo rápido e simples",
        "Snelle samenvatting op één blik", "Szybkie podsumowanie", "Краткий обзор результата", "初心者向けサマリー（概要）"
    },
    [U_COACH_CALLOUT] = {
        "Want custom voice adjustments & guided drills based on this recording?",
        "Möchtest du individuelle Stimm-Tipps & Übungen passend zu dieser Aufnahme?",
        "¿Quieres consejos y ejercicios personalizados basados en esta grabación?",
        "Voulez-vous des conseils vocaux et exercices adaptés à cet enregistrement ?",
        "Vuoi consigli vocali personalizzati ed esercizi mirati su questa registrazione?",
        "Quer dicas vocais personalizadas e exercícios baseados nesta gravação?",
        "Wil je persoonlijke stemoefeningen en tips op basis van deze opname?",
        "Chcesz dopasowane wskazówki i ćwiczenia na podstawie tego nagrania?",
        "Хотите персональные советы и упражнения на основе этой записи?",
        "この録音に基づいた個別アドバイスとトレーニングを見ますか？"
    },
    [U_OPEN_COACHING] = {
        "Open Voice Coaching →", "Zum Stimm-Coaching →", "Abrir entrenamiento →", "Ouvrir coaching →", "Apri Coaching →",
        "Abrir treino →", "Open Coaching →", "Otwórz trening →", "Перейти к тренировке →", "トレーニングを開く →"
    },
    [U_RADAR_TITLE] = {
        "5-Pillar Voice Profile", "5-Merkmale-Stimmprofil", "Perfil vocal de 5 pilares", "Profil vocal à 5 piliers", "Profilo vocale a 5 pilastri",
        "Perfil vocal de 5 pilares", "5-Pijler Stemprofiel", "5-filarowy profil głosu", "Профиль голоса (5 осей)", "5指標ボイスプロファイル"
    },
    [U_RADAR_SUB_F] = {
        "Female Alignment (Outer = 100% F)", "Weibliche Ausrichtung (Außen = 100% W)", "Alineación femenina (Ext. = 100% F)",
        "Alignement féminin (Ext. = 100% F)", "Allineamento femminile (Est. = 100% F)", "Alinhamento feminino (Ext. = 100% F)",
        "Vrouwelijke richting (Buiten = 100% V)", "Profil żeński (Zewn. = 100% Ż)", "Женский профиль (Край = 100% Ж)", "女性寄り指標 (外側 = 100% 女性)"
    },
    [U_RADAR_SUB_M] = {
        "Male Alignment (Outer = 100% M)", "Männliche Ausrichtung (Außen = 100% M)", "Alineación masculina (Ext. = 100% M)",
        "Alignement masculin (Ext. = 100% M)", "Allineamento maschile (Est. = 100% M)", "Alinhamento masculino (Ext. = 100% M)",
        "Mannelijke richting (Buiten = 100% M)", "Profil męski (Zewn. = 100% M)", "Мужской профиль (Край = 100% М)", "男性寄り指標 (外側 = 100% 男性)"
    },
    [U_RADAR_SUB_NB] = {
        "Neutral Balance (Outer = 100% Overlap)", "Neutrale Balance (Außen = 100% Neutral)", "Balance neutro (Ext. = 100% Neutro)",
        "Équilibre neutre (Ext. = 100% Neutre)", "Equilibrio neutro (Est. = 100% Neutro)", "Equilíbrio neutro (Ext. = 100% Neutro)",
        "Neutrale balans (Buiten = 100% Neutraal)", "Balans neutralny (Zewn. = 100% Neutr.)", "Нейтральный баланс (Край = 100%)", "中立バランス (外側 = 100% 中立)"
    },
    [U_AX_PITCH] = { "Pitch F0", "Tonhöhe", "Tono F0", "Hauteur", "Tono F0", "Tom F0", "Toon F0", "Ton F0", "Тон F0", "音高 F0" },
    [U_AX_VTL]   = { "Vocal Tract", "Stimmtrakt", "Tracto", "Conduit", "Tratto", "Trato", "Kanaal", "Trakt", "Тракт", "声道長" },
    [U_AX_VOWEL] = { "Vowels", "Vokale", "Vocales", "Voyelles", "Vocali", "Vogais", "Klinkers", "Samogł.", "Гласные", "母音" },
    [U_AX_SOFT]  = { "Softness", "Stimmquelle", "Suavidad", "Douceur", "Morbidezza", "Suavidade", "Zachtheid", "Miękkość", "Мягкость", "柔らかさ" },
    [U_AX_SIB]   = { "Sibilants", "S-Laute", "Sibilantes", "Sifflantes", "Sibilanti", "Sibilantes", "Sisklank", "Syczące", "Сибилянты", "サ行鋭さ" },
    [U_MEASURED] = { "Measured", "Gemessen", "Medido", "Mesuré", "Misurato", "Medido", "Gemeten", "Zmierzono", "Измерено", "実測値" },
    [U_TYP_RANGE]= { "Typical Range", "Typischer Bereich", "Rango típico", "Plage typique", "Intervallo tipico", "Faixa típica", "Typisch bereik", "Typowy zakres", "Типичный диапазон", "標準範囲" },
    [U_WEIGHT]   = { "Weight", "Gewicht", "Peso", "Poids", "Peso", "Peso", "Gewicht", "Waga", "Вес", "重み" },
    [U_LEANS_F]  = { "Leans Female", "Tendenz Weiblich", "Tiende a femenino", "Tendance féminine", "Tende al femminile", "Tende ao feminino", "Neigt vrouwelijk", "Blisko żeńskiego", "Женский уклон", "女性傾向" },
    [U_LEANS_M]  = { "Leans Male", "Tendenz Männlich", "Tiende a masculino", "Tendance masculine", "Tende al maschile", "Tende ao masculino", "Neigt mannelijk", "Blisko męskiego", "Мужской уклон", "男性傾向" },
    [U_NEUTRAL_OV] = { "Neutral Overlap", "Neutraler Übergang", "Solapamiento neutro", "Zone neutre", "Zona neutra", "Sobreposição neutra", "Neutrale overlap", "Strefa neutralna", "Нейтральная зона", "中立重複域" },
    [U_NOT_MEASURED] = { "Not Measured", "Nicht messbar", "No medido", "Non mesuré", "Non misurato", "Não medido", "Niet gemeten", "Nie zmierzono", "Не измерено", "計測不可" },
    [U_FEMALE_W] = { "Female", "Weiblich", "Femenino", "Féminin", "Femminile", "Feminino", "Vrouwelijk", "Żeński", "Жен.", "女性" },
    [U_MALE_W]   = { "Male", "Männlich", "Masculino", "Masculin", "Maschile", "Masculino", "Mannelijk", "Męski", "Муж.", "男性" },
    [U_NEUTRAL_W]= { "Neutral", "Neutral", "Neutro", "Neutre", "Neutro", "Neutro", "Neutraal", "Neutralny", "Нейтр.", "中立" },
    [U_OBS_TITLE] = {
        "Additional Observations & Recording Notes", "Zusätzliche Hinweise & Aufnahme-Qualität", "Observaciones y calidad de grabación",
        "Observations et notes d'enregistrement", "Osservazioni e qualità audio", "Observações e qualidade da gravação",
        "Aanvullende opmerkingen", "Dodatkowe uwagi i jakość nagrania", "Дополнительные заметки", "補足と録音品質メモ"
    },
    [U_OBS_CLEAN] = {
        "Clean single-speaker voice recording; no clipping or unusual artifacts detected.",
        "Saubere Einzelsprecher-Aufnahme ohne Übersteuerung oder Störungen.",
        "Grabación limpia de una sola voz; sin distorsión ni artefactos.",
        "Enregistrement clair d'une seule voix ; aucune saturation détectée.",
        "Registrazione vocale pulita di un singolo parlatore; nessuna distorsione.",
        "Gravação limpa de um único locutor; sem distorção ou ruído incomum.",
        "Schone opname van één spreker; geen vervorming gedetecteerd.",
        "Czyste nagranie jednego mówcy; brak przesterów i zakłóceń.",
        "Чистая запись одного диктора; перегрузок и артефактов не обнаружено.",
        "単一話者のクリーンな録音です。音割れやノイズ異常はありません。"
    },
    [U_COACH_TITLE] = {
        "Personalized Voice Coaching", "Personalisiertes Stimm-Coaching", "Entrenamiento Vocal Personalizado",
        "Coaching Vocal Personnalisé", "Voice Coaching Personalizzato", "Treinamento Vocal Personalizado",
        "Persoonlijke Stemcoaching", "Spersonalizowany Trening Głosu", "Персональный голосовой коучинг", "パーソナライズド・ボイストレーニング"
    },
    [U_COACH_DESC] = {
        "Select what you identify as to unlock custom, data-driven adjustments and exercises tailored to this recording.",
        "Wähle deine Identität, um individuelle, auf diese Aufnahme abgestimmte Tipps freizuschalten.",
        "Elige cómo te identificas para desbloquear consejos y ejercicios adaptados a esta grabación.",
        "Choisissez votre identité pour débloquer des exercices adaptés à cet enregistrement.",
        "Seleziona come ti identifichi per sbloccare esercizi su misura per questa registrazione.",
        "Selecione como você se identifica para desbloquear dicas e exercícios para esta gravação.",
        "Kies hoe je je identificeert om persoonlijke tips en oefeningen voor deze opname te tonen.",
        "Wybierz swoją tożsamość, aby odblokować dopasowane wskazówki i ćwiczenia.",
        "Выберите желаемое направление, чтобы открыть персональные упражнения по этой записи.",
        "目指す声の方向性を選択すると、この録音に合わせた個別アドバイスと練習メニューが表示されます。"
    },
    [U_ID_F]  = { "♀ Identify as Female (More Female)", "♀ Identität: Weiblich (Weiblicher)", "♀ Identidad femenina (Más femenina)", "♀ Identité féminine (Plus féminine)", "♀ Identità femminile (Più femminile)", "♀ Identidade feminina (Mais feminina)", "♀ Vrouwelijk (Vrouwelijker)", "♀ Kobieca (Bardziej żeński)", "♀ Женский тембр", "♀ 女性らしく" },
    [U_ID_M]  = { "♂ Identify as Male (More Male)", "♂ Identität: Männlich (Männlicher)", "♂ Identidad masculina (Más masculina)", "♂ Identité masculine (Plus masculine)", "♂ Identità maschile (Più maschile)", "♂ Identidade masculina (Mais masculina)", "♂ Mannelijk (Mannelijker)", "♂ Męska (Bardziej męski)", "♂ Мужской тембр", "♂ 男性らしく" },
    [U_ID_NB] = { "⚧ Identify as Nonbinary (Neutral)", "⚧ Identität: Nonbinär (Neutral)", "⚧ Identidad no binaria (Neutral)", "⚧ Identité non binaire (Neutre)", "⚧ Identità non binaria (Neutro)", "⚧ Identidade não binária (Neutro)", "⚧ Non-binair (Neutraal)", "⚧ Niebinarna (Neutralny)", "⚧ Нейтральный тембр", "⚧ ノンバイナリー (中性的)" },
    [U_HIDE_TIPS] = { "Reset / Hide Tips", "Tipps ausblenden", "Ocultar consejos", "Masquer les conseils", "Nascondi consigli", "Ocultar dicas", "Tips verbergen", "Ukryj porady", "Скрыть советы", "ヒントを非表示" },
    [U_LOCKED_MSG] = {
        "Voice coaching recommendations stay hidden until you choose Female, Male, or Nonbinary above.",
        "Stimm-Empfehlungen bleiben verborgen, bis du oben Weiblich, Männlich oder Nonbinär auswählst.",
        "Las recomendaciones permanecen ocultas hasta que selecciones una opción arriba.",
        "Les conseils restent masqués jusqu'à ce que vous choisissiez une option ci-dessus.",
        "I consigli restano nascosti finché non scegli un'opzione qui sopra.",
        "As recomendações ficam ocultas até você selecionar uma opção acima.",
        "Tips blijven verborgen totdat je hierboven een voorkeur kiest.",
        "Wskazówki pozostają ukryte, dopóki nie wybierzesz opcji powyżej.",
        "Рекомендации скрыты, пока вы не выберете желаемое направление выше.",
        "上で目標を選択するまで、トレーニング内容は非表示になっています。"
    },
    [U_GOAL_F]  = { "Goal: Sound More Female — Personalized Roadmap", "Ziel: Weiblicher klingen — Persönlicher Fahrplan", "Objetivo: Sonar más femenina — Plan personalizado", "Objectif : Voix plus féminine — Plan personnalisé", "Obiettivo: Suono più femminile — Piano su misura", "Objetivo: Soar mais feminina — Roteiro personalizado", "Doel: Vrouwelijker klinken — Persoonlijk plan", "Cel: Głos bardziej żeński — Twój plan", "Цель: более женственное звучание — План", "目標：より女性らしい声 — 個別ロードマップ" },
    [U_GOAL_M]  = { "Goal: Sound More Male — Personalized Roadmap", "Ziel: Männlicher klingen — Persönlicher Fahrplan", "Objetivo: Sonar más masculino — Plan personalizado", "Objectif : Voix plus masculine — Plan personnalisé", "Obiettivo: Suono più maschile — Piano su misura", "Objetivo: Soar mais masculino — Roteiro personalizado", "Doel: Mannelijker klinken — Persoonlijk plan", "Cel: Głos bardziej męski — Twój plan", "Цель: более мужественное звучание — План", "目標：より男性らしい声 — 個別ロードマップ" },
    [U_GOAL_NB] = { "Goal: Sound Balanced & Neutral — Personalized Roadmap", "Ziel: Ausgewogene / neutrale Stimme — Persönlicher Fahrplan", "Objetivo: Voz neutra y equilibrada — Plan personalizado", "Objectif : Voix neutre et équilibrée — Plan personnalisé", "Obiettivo: Voce neutra ed equilibrata — Piano su misura", "Objetivo: Voz neutra e equilibrada — Roteiro personalizado", "Doel: Gebalanceerd en neutraal — Persoonlijk plan", "Cel: Głos neutralny — Twój plan", "Цель: сбалансированный нейтральный тембр", "目標：中性的でバランスの取れた声 — 個別プラン" },
    [U_DRILL_LBL] = { "Guided Drill", "Übung", "Ejercicio guiado", "Exercice guidé", "Esercizio guidato", "Exercício guiado", "Gerichte oefening", "Ćwiczenie", "Упражнение", "ガイド練習" },
    [U_PRACTICE_LIVE] = { "Practice in Live Mode", "Im Live-Modus üben", "Practicar en vivo", "Pratiquer en direct", "Pratica dal vivo", "Praticar ao vivo", "Oefen in live-modus", "Ćwicz na żywo", "Тренировать в Live", "ライブで練習" },
    [U_PRIO_HIGH] = { "HIGH IMPACT", "GROSSER EFFEKT", "ALTO IMPACTO", "FORT IMPACT", "ALTO IMPATTO", "ALTO IMPACTO", "HOGE IMPACT", "DUŻY WPŁYW", "ВАЖНО", "効果大" },
    [U_PRIO_MED]  = { "FINE-TUNE", "FEINSCHLIFF", "AJUSTE FINO", "AFFINAGE", "RIFINITURA", "AJUSTE FINO", "VERFIJNING", "DOPRACOWANIE", "ТОЧНАЯ НАСТРОЙКА", "微調整" },
    [U_PRIO_STR]  = { "ON TARGET", "STÄRKE", "EN OBJETIVO", "DANS LA CIBLE", "IN TARGET", "NO ALVO", "OP DOEL", "W CELU", "В НОРМЕ", "適正" },
    [U_CHART_PITCH_T] = {
        "Voice Pitch Over Time (Hz) & Speech Loudness", "Stimmhöhe im Zeitverlauf (Hz) & Lautstärke", "Evolución del tono (Hz) y volumen",
        "Évolution de la hauteur (Hz) et intensité", "Andamento del tono (Hz) e volume", "Evolução do tom (Hz) e volume",
        "Toonhoogte in de tijd (Hz) & luidheid", "Wysokość tonu (Hz) i głośność w czasie", "График высоты тона (Гц) и громкости", "音高 (Hz) と発話音量の推移"
    },
    [U_YOUR_MEDIAN] = { "Your Median", "Dein Mittelwert", "Tu mediana", "Votre médiane", "La tua mediana", "Sua mediana", "Jouw mediaan", "Twoja mediana", "Ваша медиана", "中央値" },
    [U_CHART_HIST] = {
        "Pitch Distribution Compared to Typical Female & Male Voices", "Tonhöhen-Verteilung im Vergleich zu weiblichen & männlichen Normwerten",
        "Distribución del tono frente a voces típicas", "Distribution de la hauteur par rapport aux normes",
        "Distribuzione del tono rispetto alle medie", "Distribuição do tom comparada a médias típicas",
        "Toonhoogteverdeling t.o.v. normwaarden", "Rozkład wysokości tonu na tle norm", "Распределение тона в сравнении с нормами", "音高分布と標準声域の比較"
    },
    [U_TYP_MALE] = { "Typical Male", "Typ. Männlich", "Masc. típico", "Masc. typique", "Masch. tipico", "Masc. típico", "Typ. Man", "Typ. Męski", "Норма Муж.", "標準男性" },
    [U_TYP_FEMALE] = { "Typical Female", "Typ. Weiblich", "Fem. típico", "Fém. typique", "Femm. tipico", "Fem. típico", "Typ. Vrouw", "Typ. Żeński", "Норма Жен.", "標準女性" },
    [U_CHART_VOWEL] = {
        "Vowel Clarity Map (Mouth Openness F1 vs. Brightness F2)", "Vokalkarte (Mundöffnung F1 vs. Helligkeit F2)",
        "Mapa vocálico (Apertura F1 vs. Brillo F2)", "Carte des voyelles (Ouverture F1 vs. Clarté F2)",
        "Mappa vocalica (Apertura F1 vs. Brillantezza F2)", "Mapa de vogais (Abertura F1 vs. Brilho F2)",
        "Klinkerkaart (Mondopening F1 vs. Helderheid F2)", "Mapa samogłosek (F1 vs. F2)", "Карта гласных (F1 / F2)", "母音マップ (口の開き F1 vs. 明るさ F2)"
    },
    [U_F2_AXIS] = {
        "F2 (Hz) — Bright / Front  <--->  Back", "F2 (Hz) — Hell / Vorne  <--->  Hinten", "F2 (Hz) — Frontal / Brillante  <--->  Posterior",
        "F2 (Hz) — Avant / Clair  <--->  Arrière", "F2 (Hz) — Anteriore / Chiaro  <--->  Posteriore", "F2 (Hz) — Frontal / Brilhante  <--->  Posterior",
        "F2 (Hz) — Voor / Helder  <--->  Achter", "F2 (Hz) — Przednie / Jasne  <--->  Tylne", "F2 (Гц) — Передний ряд  <--->  Задний", "F2 (Hz) — 前舌・明るい  <--->  後舌"
    },
    [U_CHART_RES] = {
        "Resonance Frequencies (F1–F4) & Estimated Throat Size", "Resonanzfrequenzen (F1–F4) & geschätzte Halsgröße",
        "Frecuencias de resonancia (F1–F4) y tracto vocal", "Fréquences de résonance (F1–F4) & conduit vocal",
        "Frequenze di risonanza (F1–F4) e dimensione del tratto", "Frequências de ressonância (F1–F4) e trato vocal",
        "Resonantiefrequenties (F1–F4) & spraakkanaal", "Częstotliwości rezonansu (F1–F4) i trakt", "Резонансные частоты (F1–F4) и размер тракта", "共鳴周波数 (F1–F4) と声道長"
    },
    [U_VTL_SUB] = {
        "Estimated Vocal Tract Length (Throat + Mouth Size)", "Geschätzte Stimmtrakt-Länge (Hals + Mundraum)",
        "Longitud estimada del tracto vocal (garganta + boca)", "Longueur estimée du conduit vocal (gorge + bouche)",
        "Lunghezza stimata del tratto vocale (gola + bocca)", "Comprimento estimado do trato vocal (garganta + boca)",
        "Geschatte lengte spraakkanaal (keel + mond)", "Szacowana długość traktu głosowego", "Оценка длины речевого тракта", "推定声道長 (喉と口腔の大きさ)"
    },
    [U_YOU_WORD] = { "You", "Du", "Tú", "Vous", "Tu", "Você", "Jij", "Ty", "Вы", "あなた" },
    [U_COPY_REPORT] = { "Copy Full Report", "Bericht kopieren", "Copiar informe", "Copier le rapport", "Copia report", "Copiar relatório", "Kopieer rapport", "Kopiuj raport", "Копировать отчёт", "レポートをコピー" },
    [U_COPIED] = { "Copied!", "Kopiert!", "¡Copiado!", "Copié !", "Copiato!", "Copiado!", "Gekopieerd!", "Skopiowano!", "Скопировано!", "コピー済み!" },
    [U_DET_SEC1] = { "1. Recording & Signal Quality", "1. Aufnahme- & Signalqualität", "1. Calidad de grabación y señal", "1. Qualité d'enregistrement et signal", "1. Qualità audio e segnale", "1. Qualidade da gravação e sinal", "1. Opname- & signaalkwaliteit", "1. Jakość nagrania i sygnału", "1. Качество записи и сигнала", "1. 録音と信号品質" },
    [U_DET_SEC2] = { "2. Complete Acoustic Metrics", "2. Vollständige Akustik-Metriken", "2. Métricas acústicas completas", "2. Métriques acoustiques complètes", "2. Metriche acustiche complete", "2. Métricas acústicas completas", "2. Volledige akoestische metingen", "2. Pełne metryki akustyczne", "2. Полные акустические метрики", "2. 詳細音響メトリクス" },
    [U_DET_SEC3] = { "3. Timeline Segment Breakdown (0.5s Windows)", "3. Zeitabschnitts-Analyse (0,5-s-Fenster)", "3. Segmentos de tiempo (ventanas de 0.5s)", "3. Segments temporels (fenêtres de 0,5s)", "3. Analisi temporale (finestre da 0,5s)", "3. Segmentos temporais (janelas de 0,5s)", "3. Tijdlijnsegmenten (0,5s-vensters)", "3. Segmenty czasowe (okna 0,5s)", "3. Временные сегменты (шаг 0.5 с)", "3. 0.5秒ごとの時間解析テーブル" },
    [U_DET_NOSEG] = { "No voiced segments detected in this recording.", "Keine stimmhaften Abschnitte in dieser Aufnahme.", "No se detectaron segmentos con voz.", "Aucun segment voisé détecté.", "Nessun segmento vocale rilevato.", "Nenhum segmento vocal detectado.", "Geen stemhebbende segmenten gevonden.", "Brak wykrytych segmentów mowy.", "Голосовые сегменты не найдены.", "有声音区間が検出されませんでした。" },
    [U_COL_WIN]  = { "Window", "Fenster", "Ventana", "Fenêtre", "Finestra", "Janela", "Venster", "Okno", "Окно", "区間" },
    [U_COL_F0]   = { "Pitch (F0)", "Tonhöhe (F0)", "Tono (F0)", "Hauteur (F0)", "Tono (F0)", "Tom (F0)", "Toon (F0)", "Ton (F0)", "Тон (F0)", "音高 (F0)" },
    [U_COL_HNR]  = { "Clarity (HNR)", "Klarheit (HNR)", "Claridad (HNR)", "Clarté (HNR)", "Chiarezza (HNR)", "Clareza (HNR)", "Helderh. (HNR)", "Czystość (HNR)", "Чистота (HNR)", "明瞭度 (HNR)" },
    [U_COL_FMT]  = { "Formants F1–F4 (Hz)", "Formanten F1–F4 (Hz)", "Formantes F1–F4 (Hz)", "Formants F1–F4 (Hz)", "Formanti F1–F4 (Hz)", "Formantes F1–F4 (Hz)", "Formanten F1–F4 (Hz)", "Formanty F1–F4 (Hz)", "Форманты F1–F4 (Гц)", "フォルマント F1–F4 (Hz)" },
    [U_COL_LOCF] = { "Local % Female", "Lokal % Weiblich", "% Fem. local", "% Fém. local", "% Femm. locale", "% Fem. local", "Lokaal % V", "% Żeński lok.", "% Жен. (лок.)", "区間女性度%" },
    [U_NA]       = { "N/A", "k.A.", "N/D", "N/D", "N/D", "N/D", "n.v.t.", "b.d.", "Н/Д", "N/A" },
    [U_ACTIVE]   = { "Active", "Aktiv", "Activo", "Actif", "Attivo", "Ativo", "Actief", "Aktywny", "Активно", "有効" },
    [U_LIMITED]  = { "Limited", "Eingeschränkt", "Limitado", "Limité", "Limitato", "Limitado", "Beperkt", "Ogranicz.", "Огранич.", "制限" },
    [U_SET_TITLE]= { "Settings", "Einstellungen", "Ajustes", "Paramètres", "Impostazioni", "Configurações", "Instellingen", "Ustawienia", "Настройки", "設定" },
    [U_SET_GRP1] = { "Language, Theme & Explanations", "Sprache, Design & Erklärungen", "Idioma, tema y explicaciones", "Langue, thème et explications", "Lingua, tema e spiegazioni", "Idioma, tema e explicações", "Taal, thema en uitleg", "Język, motyw i wyjaśnienia", "Язык, тема и стиль", "言語・テーマ・解説レベル" },
    [U_SET_LANG] = { "Language", "Sprache", "Idioma", "Langue", "Lingua", "Idioma", "Taal", "Język", "Язык", "言語" },
    [U_SET_THEME]= { "Color Theme", "Farbschema (Theme)", "Tema de color", "Thème de couleur", "Tema colori", "Tema de cores", "Kleurthema", "Motyw kolorów", "Цветовая тема", "カラーテーマ" },
    [U_SET_DARK] = { "Dark", "Dunkel", "Oscuro", "Sombre", "Scuro", "Escuro", "Donker", "Ciemny", "Тёмная", "ダーク" },
    [U_SET_LIGHT]= { "Light", "Hell", "Claro", "Clair", "Chiaro", "Claro", "Licht", "Jasny", "Светлая", "ライト" },
    [U_SET_EXPL] = { "Explanation Style", "Erklärungs-Detailgrad", "Estilo de explicación", "Style d'explication", "Stile spiegazioni", "Estilo de explicação", "Uitlegstijl", "Poziom wyjaśnień", "Стиль пояснений", "解説の詳しさ" },
    [U_EXPL_COMB]= { "Combined", "Kombiniert", "Combinado", "Combiné", "Combinato", "Combinado", "Gecombineerd", "Połączony", "Смешанный", "標準 (両方)" },
    [U_EXPL_BEG] = { "Beginner", "Einsteiger", "Principiante", "Débutant", "Base", "Iniciante", "Beginner", "Początkujący", "Простой", "初心者向け" },
    [U_EXPL_EXP] = { "Expert", "Experte", "Experto", "Expert", "Esperto", "Especialista", "Expert", "Ekspert", "Экспертный", "専門的" },
    [U_SET_GRP2] = { "Audio Input & Output Devices", "Audio-Ein- & Ausgabegeräte", "Dispositivos de audio", "Périphériques audio", "Dispositivi audio", "Dispositivos de áudio", "Audio-in- & uitvoer", "Urządzenia audio", "Аудиоустройства", "入出力オーディオデバイス" },
    [U_SET_MIC]  = { "Standard Input (Microphone)", "Eingabegerät (Mikrofon)", "Entrada estándar (Micrófono)", "Entrée standard (Microphone)", "Ingresso standard (Microfono)", "Entrada padrão (Microfone)", "Standaardinvoer (Microfoon)", "Wejście domyślne (Mikrofon)", "Микрофон (вход)", "標準入力 (マイク)" },
    [U_SET_OUT]  = { "Standard Output (Speakers)", "Ausgabegerät (Lautsprecher)", "Salida estándar (Altavoces)", "Sortie standard (Haut-parleurs)", "Uscita standard (Altoparlanti)", "Saída padrão (Alto-falantes)", "Standaarduitvoer (Luidsprekers)", "Wyjście domyślne (Głośniki)", "Динамики (выход)", "標準出力 (スピーカー)" },
    [U_SET_BOOST]= { "Auto-Boost Quiet Audio on Playback", "Leise Aufnahmen beim Abspielen verstärken", "Amplificar audio bajo al reproducir", "Amplifier les sons faibles en lecture", "Amplifica audio basso in riproduzione", "Ampliar áudio baixo ao reproduzir", "Stille audio versterken bij afspelen", "Wzmacniaj ciche nagrania", "Усиливать тихий звук при воспроизв.", "再生時に小音量を自動補正" },
    [U_SET_REFR] = { "Refresh Connected Audio Devices", "Verbundene Audiogeräte neu laden", "Actualizar dispositivos conectados", "Actualiser les périphériques audio", "Aggiorna dispositivi audio", "Atualizar dispositivos de áudio", "Audioapparaten vernieuwen", "Odśwież urządzenia audio", "Обновить список устройств", "接続中のデバイスを再読込" },
    [U_REFR_BTN] = { "Refresh", "Aktualisieren", "Actualizar", "Actualiser", "Aggiorna", "Atualizar", "Vernieuwen", "Odśwież", "Обновить", "更新" },
    [U_SET_GRP3] = { "Live Recording & Sensitivity", "Live-Aufnahme & Raumgeräusch-Filter", "Grabación en vivo y sensibilidad", "Enregistrement live et sensibilité", "Registrazione live e sensibilità", "Gravação ao vivo e sensibilidade", "Live-opname & gevoeligheid", "Nagrywanie na żywo i czułość", "Запись и фильтр шума", "ライブ録音とノイズ感度" },
    [U_SET_AUTO] = { "Live Auto-Stop Timer", "Automatischer Aufnahme-Stopp", "Temporizador auto-stop", "Minuteur d'arrêt auto", "Timer stop automatico", "Parada automática", "Auto-stop timer", "Automatyczne zatrzymanie", "Авто-стоп записи", "自動停止タイマー" },
    [U_MANUAL]   = { "Manual", "Manuell", "Manual", "Manuel", "Manuale", "Manual", "Handmatig", "Ręcznie", "Вручную", "手動" },
    [U_SET_GATE] = { "Background Noise & Silence Filter", "Hintergrundgeräusche-Filter (Raum-Filter)", "Filtro de ruido ambiental", "Filtre de bruit de fond", "Filtro rumore di fondo", "Filtro de ruído de fundo", "Achtergrondruis-filter", "Filtr szumu otoczenia", "Фильтр фонового шума", "背景ノイズ・無音フィルター" },
    [U_SET_GATE_SUB] = {
        "Controls how easily quiet sounds count as your voice vs. background room noise:",
        "Legt fest, ab welcher Lautstärke Töne als deine Stimme statt als Raumgeräusch zählen:",
        "Define cuándo un sonido bajo cuenta como tu voz frente al ruido de fondo:",
        "Règle le seuil distinguant votre voix des bruits de fond de la pièce :",
        "Controlla la soglia tra la tua voce e il rumore ambientale:",
        "Define quando sons baixos contam como voz ou ruído de fundo:",
        "Bepaalt wanneer zachte geluiden als jouw stem of als ruis worden gezien:",
        "Określa próg między Twoim głosem a szumem tła w pokoju:",
        "Определяет порог распознавания речи на фоне шума комнаты:",
        "小さい音が声と環境ノイズのどちらと判定されるかを調整します："
    },
    [U_GATE_0] = { "Quiet Room — Picks up soft speech (may catch background noise)", "Ruhiger Raum — Erfasst auch leises Sprechen (empfindlich)", "Sala silenciosa — Capta voz suave (sensible)", "Pièce calme — Capte la voix douce (sensible)", "Stanza silenziosa — Rileva voce bassa", "Ambiente calmo — Capta fala baixa", "Stille kamer — Pakt zachte spraak op", "Cichy pokój — Wykrywa cichą mowę", "Тихая комната — ловит тихую речь", "静かな部屋 — 小さな声も拾う（高感度）" },
    [U_GATE_1] = { "Normal Room (Recommended) — Ignores light hums, keeps natural speech", "Normaler Raum (Empfohlen) — Blendet leichtes Surren aus", "Sala normal (Recomendado) — Ignora zumbidos leves", "Pièce normale (Recommandé) — Ignore les légers bruits", "Stanza normale (Consigliato) — Ignora brusii lievi", "Ambiente normal (Recomendado) — Ignora ruídos leves", "Normale kamer (Aanbevolen) — Negeert licht gezoem", "Normalny pokój (Zalecane) — Ignoruje lekki szum", "Обычная комната (Рекомендуется)", "通常の部屋（推奨）— 軽い環境音を除外" },
    [U_GATE_2] = { "Noisy Room (PC Fan / AC) — Blocks loud room noise (speak clearly)", "Lauter Raum (Lüfter / Klima) — Filtert starke Störgeräusche", "Sala ruidosa (Ventilador) — Bloquea ruido fuerte", "Pièce bruyante (Ventilo / Clim) — Bloque le bruit fort", "Stanza rumorosa (Ventola) — Blocca rumori forti", "Ambiente barulhento (Ventoinha) — Bloqueia ruído forte", "Luidruchtige kamer — Blokkeert sterke ruis", "Głośny pokój (Wentylator) — Blokuje silny szum", "Шумная комната — блокирует сильный шум", "騒がしい部屋（ファン等）— 強いノイズを遮断" },
    [U_SYS_DEF] = { "System Default", "Systemstandard", "Predeterminado", "Par défaut", "Predefinito", "Padrão do sistema", "Systeemstandaard", "Domyślne systemu", "По умолчанию", "システム既定" },
    [U_HELP_TITLE] = { "Help & About", "Hilfe & Über", "Ayuda e información", "Aide & À propos", "Aiuto e info", "Ajuda e Sobre", "Help & Over", "Pomoc i o programie", "Справка и о программе", "ヘルプとバージョン情報" },
    [U_AUTHOR_BADGE] = { "Author: N3K0CH1", "Autor: N3K0CH1", "Autor: N3K0CH1", "Auteur : N3K0CH1", "Autore: N3K0CH1", "Autor: N3K0CH1", "Auteur: N3K0CH1", "Autor: N3K0CH1", "Автор: N3K0CH1", "作者: N3K0CH1" },
    [U_HELP_ABOUT] = { "About & Credits", "Über dieses Programm", "Acerca de y créditos", "À propos et crédits", "Informazioni e crediti", "Sobre e Créditos", "Over & Credits", "O programie", "О программе", "クレジット" },
    [U_HELP_APP_K] = { "Application", "Anwendung", "Aplicación", "Application", "Applicazione", "Aplicativo", "Applicatie", "Aplikacja", "Приложение", "アプリ名" },
    [U_HELP_VER_K] = { "Software Version", "Software-Version", "Versión", "Version", "Versione", "Versão", "Versie", "Wersja", "Версия", "バージョン" },
    [U_HELP_AUTH_K]= { "Author / Developer", "Autor / Entwickler", "Autor / Desarrollador", "Auteur / Développeur", "Autore / Sviluppatore", "Autor / Desenvolvedor", "Auteur / Ontwikkelaar", "Autor / Twórca", "Автор / Разработчик", "開発者" },
    [U_HELP_ENG_K] = { "Analysis Engine", "Analyse-Kern", "Motor de análisis", "Moteur d'analyse", "Motore di analisi", "Motor de análise", "Analyse-engine", "Silnik analizy", "Движок анализа", "解析エンジン" },
    [U_HELP_ENG_V] = { "5-Pillar Acoustic & Psychoacoustic DSP", "5-Säulen-Akustik-Engine (F0, VTL, F1-F4, HNR, S)", "DSP Acústico de 5 Pilares", "DSP Acoustique à 5 Piliers", "DSP Acustico a 5 Pilastri", "DSP Acústico de 5 Pilares", "5-Pijler Akoestische DSP", "5-filarowy silnik DSP", "5-осевой акустический DSP", "5指標音響・心理音響DSP" },
    [U_HELP_GUIDE] = { "Quick User Guide", "Kurzanleitung", "Guía rápida de uso", "Guide rapide", "Guida rapida", "Guia rápido", "Korte handleiding", "Szybka instrukcja", "Краткое руководство", "クイックガイド" },
    [U_G1_T] = { "1. Upload Audio or Record Live", "1. Datei analysieren oder live aufnehmen", "1. Subir audio o grabar en vivo", "1. Charger un fichier ou enregistrer", "1. Carica audio o registra live", "1. Enviar áudio ou gravar ao vivo", "1. Bestand kiezen of live opnemen", "1. Wybierz plik lub nagraj na żywo", "1. Загрузите аудио или запишите", "1. 音声の読み込み・ライブ録音" },
    [U_G1_S] = {
        "Drop an audio file onto the window, click Open Audio, or use Live Record for real-time F0 pitch & rating graphs.",
        "Ziehe eine Datei ins Fenster, klicke auf Audio öffnen oder nutze die Live-Aufnahme für Echtzeit-Kurven.",
        "Suelta un archivo en la ventana o usa Grabación en vivo para ver gráficos en tiempo real.",
        "Déposez un fichier dans la fenêtre ou utilisez Enregistrement live pour voir les courbes en direct.",
        "Trascina un file nella finestra o usa Registra live per grafici di tono e valutazione in tempo reale.",
        "Solte um arquivo na janela ou use Gravar ao vivo para acompanhar gráficos em tempo real.",
        "Sleep een bestand naar het venster of gebruik Live opnemen voor directe grafieken.",
        "Upuść plik w oknie lub użyj Nagrywania na żywo, by widzieć wykresy w czasie rzeczywistym.",
        "Перетащите файл в окно или используйте запись с микрофона для графиков в реальном времени.",
        "ウィンドウに音声ファイルをドロップするか、ライブ録音でリアルタイムグラフを表示できます。"
    },
    [U_G2_T] = { "2. Overview, Radar Profile & Charts", "2. Übersicht, Stimmprofil-Netz & Diagramme", "2. Resumen, radar y gráficos", "2. Aperçu, radar et graphiques", "2. Panoramica, profilo radar e grafici", "2. Visão geral, radar e gráficos", "2. Overzicht, radar en grafieken", "2. Przegląd, radar i wykresy", "2. Обзор, профиль и графики", "2. 概要・レーダー図・各種グラフ" },
    [U_G2_S] = {
        "Review the 5 Acoustic Pillars, identity-aware 5-corner Voice Profile chart, pitch timeline, vowel map, and VTL resonance.",
        "Prüfe alle 5 Merkmale, das identitätsbezogene 5-Eck-Profil, Tonhöhen-Verlauf, Vokalkarte und Stimmtrakt.",
        "Consulta los 5 pilares, el gráfico de perfil de 5 esquinas, línea temporal, mapa vocálico y resonancia.",
        "Consultez les 5 piliers, le profil à 5 axes, la chronologie, la carte des voyelles et la résonance.",
        "Esamina i 5 pilastri, il grafico radar a 5 punte, l'andamento del tono, la mappa vocalica e la risonanza.",
        "Veja os 5 pilares, o perfil radar de 5 pontas, linha do tempo, mapa vocálico e ressonância.",
        "Bekijk de 5 pijlers, het 5-hoeksprofiel, toonverloop, klinkerkaart en resonantie.",
        "Sprawdź 5 filarów, profil 5-kątny, przebieg wysokości tonu, mapę samogłosek i rezonans.",
        "Изучите 5 параметров, 5-угольный профиль, график высоты тона, карту гласных и резонанс.",
        "5つの音響指標・5角形プロフィール図・音高推移・母音マップ・声道共鳴を確認できます。"
    },
    [U_G3_T] = { "3. Privacy-Gated Voice Coaching", "3. Geschütztes Stimm-Coaching", "3. Entrenamiento vocal privado", "3. Coaching vocal privé", "3. Coaching vocale riservato", "3. Treino vocal com privacidade", "3. Privé-afgeschermde coaching", "3. Prywatny trening głosu", "3. Приватный голосовой коучинг", "3. 目標別ボイストレーニング" },
    [U_G3_S] = {
        "Open Voice Coaching and pick Female, Male, or Nonbinary to unlock tailored drills. Tips remain hidden until you choose.",
        "Wähle im Stimm-Coaching Weiblich, Männlich oder Nonbinär, um Übungen passend zu deinem Ziel freizuschalten.",
        "Abre Entrenamiento y elige Femenina, Masculina o No binaria para desbloquear ejercicios.",
        "Ouvrez Coaching vocal et choisissez Féminin, Masculin ou Non binaire pour débloquer les exercices.",
        "Apri Voice Coaching e scegli Femminile, Maschile o Non binario per sbloccare esercizi mirati.",
        "Abra Treino vocal e escolha Feminino, Masculino ou Não binário para desbloquear exercícios.",
        "Open Stemcoaching en kies Vrouwelijk, Mannelijk of Non-binair voor oefeningen op maat.",
        "Otwórz Trening głosu i wybierz opcję Żeński, Męski lub Niebinarny, by zobaczyć porady.",
        "Откройте тренировку голоса и выберите цель — советы останутся скрытыми до выбора.",
        "目標（女性/男性/ノンバイナリー）を選ぶまでアドバイスは非表示のまま保護されます。"
    },
    [U_CLOSE] = { "Close", "Schließen", "Cerrar", "Fermer", "Chiudi", "Fechar", "Sluiten", "Zamknij", "Закрыть", "閉じる" },
    [U_EXPORT_BTN] = { "Export", "Export", "Exportar", "Exporter", "Esporta", "Exportar", "Exporteren", "Eksportuj", "Экспорт", "出力" },
    [U_EXP_AUDIO_T] = { "Audio File (.wav)", "Audiodatei (.wav)", "Archivo de audio (.wav)", "Fichier audio (.wav)", "File audio (.wav)", "Arquivo de áudio (.wav)", "Audiobestand (.wav)", "Plik audio (.wav)", "Аудиофайл (.wav)", "音声ファイル (.wav)" },
    [U_EXP_AUDIO_S] = { "Save recording as 44.1 kHz WAV", "Aufnahme als 44,1-kHz-WAV speichern", "Guardar grabación en WAV 44.1 kHz", "Enregistrer l'audio en WAV 44,1 kHz", "Salva registrazione in WAV 44.1 kHz", "Salvar gravação como WAV 44,1 kHz", "Opname opslaan als 44,1 kHz WAV", "Zapisz nagranie jako WAV 44,1 kHz", "Сохранить запись в WAV 44,1 кГц", "録音を 44.1 kHz WAV で保存" },
    [U_EXP_IMG_T] = { "Report (Image · .png)", "Bericht (Bild · .png)", "Informe (Imagen · .png)", "Rapport (Image · .png)", "Report (Immagine · .png)", "Relatório (Imagem · .png)", "Rapport (Afbeelding · .png)", "Raport (Obraz · .png)", "Отчёт (Картинка · .png)", "レポート (画像 · .png)" },
    [U_EXP_IMG_S] = { "Visual summary with charts & date", "Alle Grafiken, Werte & Datum als PNG", "Tarjeta visual con gráficos y fecha", "Fiche visuelle avec graphiques et date", "Scheda visiva con grafici e data", "Cartão visual com gráficos e data", "Overzichtskaart met grafieken & datum", "Karta z wykresami, wynikami i datą", "Сводка с графиками, датой и временем", "グラフ・指標・日時入りレポート画像" },
    [U_EXP_TXT_T] = { "Report (Text · .md)", "Bericht (Text · .md)", "Informe (Texto · .md)", "Rapport (Texte · .md)", "Report (Testo · .md)", "Relatório (Texto · .md)", "Rapport (Tekst · .md)", "Raport (Tekst · .md)", "Отчёт (Текст · .md)", "レポート (テキスト · .md)" },
    [U_EXP_TXT_S] = { "Formatted Markdown summary & table", "Formatierter Textbericht mit Datum", "Resumen de texto con fecha y métricas", "Rapport texte structuré avec date", "Report testuale formattato con data", "Relatório em texto formatado com data", "Uitgebreid tekstrapport met datum", "Sformatowany raport tekstowy z datą", "Текстовый отчёт с датой и таблицей", "日時・詳細表付きテキスト形式で保存" },
    [U_EXP_JSON_T] = { "Raw Data (.json)", "Rohdaten (.json)", "Datos JSON (.json)", "Données brutes (.json)", "Dati grezzi (.json)", "Dados brutos (.json)", "Ruwe data (.json)", "Surowe dane (.json)", "Данные JSON (.json)", "詳細データ (.json)" },
    [U_EXP_JSON_S] = { "Complete structured acoustic metrics", "Vollständige akustische Messwerte", "Métricas acústicas estructuradas", "Métriques acoustiques structurées", "Metriche acustiche strutturate", "Métricas acústicas estruturadas", "Volledige akoestische meetwaarden", "Pełne dane akustyczne w JSON", "Полные структурированные метрики", "解析データの JSON 出力" },
    [U_TOAST_SAVED_AUD] = { "Saved audio recording (WAV).", "Audiodatei (WAV) gespeichert.", "Audio guardado (WAV).", "Audio enregistré (WAV).", "Audio salvato (WAV).", "Áudio salvo (WAV).", "Audio opgeslagen (WAV).", "Zapisano plik audio (WAV).", "Аудиозапись (WAV) сохранена.", "音声ファイルを保存しました (WAV)。" },
    [U_TOAST_SAVED_IMG] = { "Saved visual report image (PNG).", "Bericht als Bild (PNG) gespeichert.", "Informe de imagen guardado (PNG).", "Rapport image enregistré (PNG).", "Report immagine salvato (PNG).", "Relatório em imagem salvo (PNG).", "Rapportafbeelding opgeslagen (PNG).", "Zapisano raport graficzny (PNG).", "Графический отчёт (PNG) сохранён.", "レポート画像を保存しました (PNG)。" },
    [U_TOAST_SAVED_TXT] = { "Saved text report (Markdown).", "Textbericht (Markdown) gespeichert.", "Informe de texto guardado (MD).", "Rapport texte enregistré (MD).", "Report testuale salvato (MD).", "Relatório em texto salvo (MD).", "Tekstrapport opgeslagen (MD).", "Zapisano raport tekstowy (MD).", "Текстовый отчёт сохранён (MD).", "テキストレポートを保存しました (MD)。" },
    [U_TOAST_SAVED_JSON] = { "Saved JSON data export.", "JSON-Daten gespeichert.", "Datos JSON guardados.", "Données JSON enregistrées.", "Dati JSON salvati.", "Dados JSON salvos.", "JSON-gegevens opgeslagen.", "Zapisano dane JSON.", "Файл JSON сохранён.", "JSON データを保存しました。" },
    [U_TOAST_SAVE_ERR] = { "Could not save file — check folder permissions.", "Datei konnte nicht gespeichert werden.", "No se pudo guardar el archivo.", "Impossible d'enregistrer le fichier.", "Impossibile salvare il file.", "Não foi possível salvar o arquivo.", "Opslaan van bestand mislukt.", "Nie udało się zapisać pliku.", "Не удалось сохранить файл.", "ファイルを保存できませんでした。" },
    [U_TOAST_NEED_AUDIO] = { "Open or record audio first to view analysis tabs.", "Öffne oder nimm zuerst Audio auf, um Tabs zu sehen.", "Abre o graba un audio primero para ver pestañas.", "Ouvrez ou enregistrez d'abord un audio.", "Apri o registra prima un audio.", "Abra ou grave um áudio primeiro.", "Open of neem eerst audio op.", "Najpierw otwórz lub nagraj głos.", "Сначала откройте или запишите голос.", "解析タブを表示するには音声を読み込むか録音してください。" },
    [U_TOAST_REANALYZING] = { "Re-analyzing with updated noise filter…", "Analysiere mit neuem Rauschfilter neu…", "Reanalizando con el filtro nuevo…", "Réanalyse avec le filtre mis à jour…", "Rianalisi con il nuovo filtro…", "Reanalisando com filtro atualizado…", "Opnieuw analyseren met nieuw filter…", "Ponowna analiza z nowym filtrem…", "Повторный анализ с новым фильтром…", "ノイズフィルターを変更して再解析中…" },
    [U_HINT_SHORTCUTS] = {
        "Supports WAV, MP3, FLAC, OGG  ·  Ctrl+O Open  ·  Ctrl+R Live  ·  Ctrl+E Export  ·  Space Play",
        "WAV, MP3, FLAC, OGG  ·  Strg+O Öffnen  ·  Strg+R Live  ·  Strg+E Export  ·  Leertaste Abspielen",
        "WAV, MP3, FLAC, OGG  ·  Ctrl+O Abrir  ·  Ctrl+R En vivo  ·  Ctrl+E Exportar  ·  Espacio Reproducir",
        "WAV, MP3, FLAC, OGG  ·  Ctrl+O Ouvrir  ·  Ctrl+R Direct  ·  Ctrl+E Exporter  ·  Espace Lecture",
        "WAV, MP3, FLAC, OGG  ·  Ctrl+O Apri  ·  Ctrl+R Live  ·  Ctrl+E Esporta  ·  Spazio Riproduci",
        "WAV, MP3, FLAC, OGG  ·  Ctrl+O Abrir  ·  Ctrl+R Ao vivo  ·  Ctrl+E Exportar  ·  Espaço Ouvir",
        "WAV, MP3, FLAC, OGG  ·  Ctrl+O Openen  ·  Ctrl+R Live  ·  Ctrl+E Exporteren  ·  Spatie Afspelen",
        "WAV, MP3, FLAC, OGG  ·  Ctrl+O Otwórz  ·  Ctrl+R Na żywo  ·  Ctrl+E Eksportuj  ·  Spacja Odtwórz",
        "WAV, MP3, FLAC, OGG  ·  Ctrl+O Открыть  ·  Ctrl+R Запись  ·  Ctrl+E Экспорт  ·  Пробел Воспр.",
        "WAV / MP3 / FLAC / OGG 対応  ·  Ctrl+O 開く  ·  Ctrl+R 録音  ·  Ctrl+E 出力  ·  Space 再生"
    },
    [U_RPT_DATE] = { "Analyzed", "Analysiert am", "Fecha", "Date", "Data", "Data", "Datum", "Data analizy", "Дата", "解析日時" },
    [U_RPT_FOOTER] = {
        "Voice Gender & Acoustic Analyzer v1.3.0  ·  by N3K0CH1",
        "Voice Gender & Acoustic Analyzer v1.3.0  ·  von N3K0CH1",
        "Voice Gender & Acoustic Analyzer v1.3.0  ·  por N3K0CH1",
        "Voice Gender & Acoustic Analyzer v1.3.0  ·  par N3K0CH1",
        "Voice Gender & Acoustic Analyzer v1.3.0  ·  di N3K0CH1",
        "Voice Gender & Acoustic Analyzer v1.3.0  ·  por N3K0CH1",
        "Voice Gender & Acoustic Analyzer v1.3.0  ·  door N3K0CH1",
        "Voice Gender & Acoustic Analyzer v1.3.0  ·  autor: N3K0CH1",
        "Voice Gender & Acoustic Analyzer v1.3.0  ·  автор: N3K0CH1",
        "Voice Gender & Acoustic Analyzer v1.3.0  ·  Author: N3K0CH1"
    },
    [U_SET_SCALE] = {
        "Interface Scale", "Oberflächen-Skalierung", "Escala de interfaz", "Échelle de l'interface",
        "Scala interfaccia", "Escala da interface", "Interface-schaal", "Skalowanie interfejsu",
        "Масштаб интерфейса", "表示サイズ"
    }
};

static inline const char *vga_ui(int li, int key) {
    if (li < 0 || li >= VGA_NUM_LANGS) li = 0;
    if (key < 0 || key >= U_KEY_COUNT) return "";
    return VGA_UI_STRS[key][li] ? VGA_UI_STRS[key][li] : VGA_UI_STRS[key][0];
}

static const char *const VGA_VERDICT_TBL[5][VGA_NUM_LANGS] = {
    { "LIKELY FEMALE", "WAHRSCHEINLICH WEIBLICH", "PROBABLE FEMENINO", "PROBABLE FÉMININ", "PROBABILMENTE FEMMINILE", "PROVÁVEL FEMININO", "WAARSCHIJNLIJK VROUW", "PRAWDOP. ŻEŃSKI", "ВЕРОЯТНО ЖЕНСКИЙ", "女性的（高確率）" },
    { "LEANING FEMALE", "EHER WEIBLICH", "TENDENCIA FEMENINA", "TENDANCE FÉMININE", "TENDENZA FEMMINILE", "TENDÊNCIA FEMININA", "NEIGT VROUWELIJK", "BLISKO ŻEŃSKIEGO", "БЛИЖЕ К ЖЕНСКОМУ", "やや女性寄り" },
    { "LIKELY MALE", "WAHRSCHEINLICH MÄNNLICH", "PROBABLE MASCULINO", "PROBABLE MASCULIN", "PROBABILMENTE MASCHILE", "PROVÁVEL MASCULINO", "WAARSCHIJNLIJK MAN", "PRAWDOP. MĘSKI", "ВЕРОЯТНО МУЖСКОЙ", "男性的（高確率）" },
    { "LEANING MALE", "EHER MÄNNLICH", "TENDENCIA MASCULINA", "TENDANCE MASCULINE", "TENDENZA MASCHILE", "TENDÊNCIA MASCULINA", "NEIGT MANNELIJK", "BLISKO MĘSKIEGO", "БЛИЖЕ К МУЖСКОМУ", "やや男性寄り" },
    { "AMBIGUOUS / ANDROGYNOUS", "UNKLAR / ANDROGYN", "AMBIGUO / ANDRÓGINO", "AMBIGU / ANDROGYNE", "AMBIGUO / ANDROGINO", "AMBÍGUO / ANDRÓGINO", "NEUTRAAL / ANDROGYN", "NIEJEDNOZNACZNY / ANDR.", "СМЕШАННЫЙ / АНДРОГИННЫЙ", "中性的・判定中間" }
};

static const char *const VGA_CONF_TBL[3][VGA_NUM_LANGS] = {
    { "High Confidence", "Hohe Sicherheit", "Alta confianza", "Confiance élevée", "Alta affidabilità", "Alta confiança", "Hoge zekerheid", "Wysoka pewność", "Высокая точность", "高い信頼度" },
    { "Moderate Confidence", "Mittlere Sicherheit", "Confianza moderada", "Confiance modérée", "Affidabilità media", "Confiança moderada", "Gemiddelde zekerheid", "Średnia pewność", "Средняя точность", "中程度の信頼度" },
    { "Low / Ambiguous Confidence", "Geringe / Unklare Sicherheit", "Confianza baja / Ambiguo", "Confiance faible / Ambigu", "Affidabilità bassa / Ambiguo", "Confiança baixa / Ambíguo", "Lage zekerheid / Neutraal", "Niska pewność / Mieszany", "Низкая точность / Смешанный", "低い信頼度（僅差）" }
};

static const char *const VGA_PASSAGE_TITLES[4][VGA_NUM_LANGS] = {
    { "Speak Freely (Own Words)", "Freies Sprechen (Eigene Worte)", "Hablar libremente (Tus palabras)", "Parler librement (Vos mots)", "Parla liberamente (Parole tue)", "Falar livremente (Suas palavras)", "Vrij spreken (Eigen woorden)", "Mów swobodnie (Własne słowa)", "Свободная речь (Своими словами)", "自由発話（自分の言葉）" },
    { "Balanced Story: The North Wind & The Sun", "Standardtext: Nordwind und Sonne", "Texto equilibrado: El viento norte y el sol", "Texte standard : La bise et le soleil", "Testo standard: La tramontana e il sole", "Texto padrão: O vento norte e o sol", "Standaardtekst: De noordenwind en de zon", "Tekst klasyczny: Wiatr północny i słońce", "Классический текст: Северный ветер и солнце", "定番朗読：北風と太陽" },
    { "Everyday Casual Speech", "Lockeres Alltagsgespräch", "Conversación cotidiana", "Discussion quotidienne", "Discorso quotidiano", "Conversa do dia a dia", "Alledaags gesprek", "Codzienna rozmowa", "Повседневный разговор", "日常の自然な会話" },
    { "Voice & Sound Calibration (Vowels + 'S' Sounds)", "Stimm- & Laut-Check (Vokale & S-Laute)", "Calibración (Vocales y sonidos 'S')", "Calibration (Voyelles et sons 'S')", "Calibrazione (Vocali e suoni 'S')", "Calibração (Vogais e sons 'S')", "Stemkalibratie (Klinkers & 'S')", "Kalibracja (Samogłoski i 'S')", "Калибровка (Гласные и звуки «С»)", "音声チェック（母音とサ行）" }
};

static const char *const VGA_PASSAGE_BODIES[4][VGA_NUM_LANGS] = {
    {
        "Speak naturally at your everyday volume and pace for 8–15 seconds.\nIdeas: Count slowly from 1 to 20, describe what you are working on today, or talk briefly about your favorite movie or meal.",
        "Sprich ganz entspannt in deiner normalen Alltagslautstärke für ca. 8–15 Sekunden.\nIdeen: Zähle langsam von 1 bis 20, erzähle kurz, was du heute noch vorhast, oder beschreibe dein liebstes Hobby oder Essen.",
        "Habla con naturalidad a tu volumen habitual durante 8–15 segundos.\nIdeas: Cuenta despacio del 1 al 20, explica qué haces hoy o habla brevemente de tu comida favorita.",
        "Parlez naturellement à votre volume habituel pendant 8 à 15 secondes.\nIdées : Comptez lentement de 1 à 20, racontez votre journée ou parlez d'un plat que vous aimez.",
        "Parla in modo naturale al tuo volume abituale per 8–15 secondi.\nIdee: Conta lentamente da 1 a 20, descrivi cosa stai facendo oggi o parla del tuo film preferito.",
        "Fale naturalmente no seu volume normal por 8 a 15 segundos.\nIdeias: Conte devagar de 1 a 20, conte o que você está fazendo hoje ou fale sobre sua comida favorita.",
        "Spreek ontspannen op jouw normale volume gedurende 8–15 seconden.\nIdeeën: Tel rustig van 1 tot 20, vertel wat je vandaag gaat doen of beschrijf je favoriete gerecht.",
        "Mów naturalnie z codzienną głośnością przez 8–15 sekund.\nPomysły: Policz powoli od 1 do 20, opowiedz krótko o dzisiejszym dniu lub ulubionym filmie.",
        "Говорите спокойно в обычном темпе и громкости 8–15 секунд.\nИдеи: медленно сосчитайте от 1 до 20 или расскажите о своих планах на сегодня.",
        "普段の声量と速さで8〜15秒ほど自然に話してください。\n例：1から20までゆっくり数える、今日の予定や好きな食べ物について簡単に話すなど。"
    },
    {
        "\"The North Wind and the Sun were disputing which was the stronger, when a traveler came along wrapped in a warm cloak. They agreed that the one who first succeeded in making the traveler take his cloak off should be considered stronger than the other.\"",
        "„Einst stritten sich Nordwind und Sonne, wer von ihnen beiden wohl der Stärkere wäre, als ein Wanderer, der in einen warmen Mantel gehüllt war, des Weges daherkam. Sie wurden einig, dass derjenige für den Stärkeren gelten sollte, der den Wanderer zwingen würde, seinen Mantel abzulegen.“",
        "«El viento del norte y el sol discutían sobre cuál de los dos era el más fuerte, cuando pasó un viajero envuelto en una cálida capa. Convinieron en que sería considerado más fuerte quien lograra primero que el viajero se quitara la capa.»",
        "« La bise et le soleil se disputaient, chacun assurant qu'il était le plus fort, quand ils ont vu un voyageur qui s'avançait, enveloppé dans son manteau. Ils sont tombés d'accord que celui qui arriverait le premier à lui faire ôter son manteau serait regardé comme le plus fort. »",
        "«Si disputavano il vento di tramontana e il sole su chi fosse più forte, quando giunse un viaggiatore avvolto in un caldo mantello. Convennero che sarebbe stato considerato più forte chi per primo fosse riuscito a far togliere il mantello al viaggiatore.»",
        "\"O vento norte e o sol discutiam sobre qual dos dois era o mais forte, quando passou um viajante envolto em uma capa quente. Concordaram que aquele que primeiro conseguisse fazer o viajante tirar a capa seria considerado mais forte.\"",
        "\"De noordenwind en de zon waren aan het redetwisten wie van hen tweeën de sterkste was, toen er een reiziger langskwam in een warme mantel gehuld. Ze spraken af dat wie de reiziger het eerst zijn mantel deed uittrekken als de sterkste zou gelden.\"",
        "„Pewnego razu wiatr północny i słońce spierali się, kto z nich jest silniejszy, gdy nadszedł wędrowiec otulony ciepłym płaszczem. Postanowili, że silniejszy okaże się ten, kto pierwszy zmusi wędrowca do zdjęcia płaszcza.”",
        "«Однажды северный ветер и солнце поспорили о том, кто из них сильнее, когда мимо них шёл путник, завёрнутый в тёплый плащ. Они договорились, что более сильным будет признан тот, кто первым заставит путника снять плащ.»",
        "「あるとき、北風と太陽がどちらが強いか言い争っていると、暖かい外套をまとった旅人が通りかかりました。二人は、先に旅人の外套を脱がせたほうを強いと認めることに決めました。」"
    },
    {
        "\"Hey! I honestly have no idea how we should organize this tomorrow morning, or if anyone already checked the schedule. Maybe we can grab a quick coffee first, see what everyone says, and figure out the rest step by step.\"",
        "„Also ich hab ehrlich gesagt gar keine Ahnung, wie wir das morgen früh am besten angehen sollen oder ob schon jemand geschaut hat. Hast du vielleicht irgendeine gute Idee? Lass uns einfach kurz einen Kaffee trinken und dann schauen wir weiter.“",
        "«¡Oye! La verdad es que no tengo ni idea de cómo organizar esto mañana por la mañana ni si alguien revisó el horario. Tal vez podemos tomar un café rápido primero y resolver el resto paso a paso.»",
        "« Salut ! Franchement, je ne sais pas du tout comment on va organiser ça demain matin, ni si quelqu'un a vérifié le planning. On peut d'abord prendre un petit café et voir la suite étape par étape. »",
        "«Ehi! Sinceramente non ho idea di come dovremmo organizzare tutto domani mattina, o se qualcuno ha già controllato gli orari. Magari prendiamo prima un caffè veloce e vediamo il resto passo dopo passo.»",
        "\"Ei! Sinceramente não tenho ideia de como vamos organizar isso amanhã de manhã, ou se alguém já viu o horário. Talvez possamos tomar um café rápido primeiro e resolver o resto passo a passo.\"",
        "\"Hé! Ik heb eerlijk gezegd geen idee hoe we dit morgenochtend het beste kunnen aanpakken of dat iemand de planning al heeft bekeken. Zullen we eerst even koffie drinken en de rest stap voor stap bekijken?\"",
        "„Hej! Szczerze mówiąc, nie mam pojęcia, jak mamy to jutro rano zorganizować ani czy ktoś sprawdził grafik. Może najpierw wypijemy szybką kawę i ustalimy resztę krok po kroku.”",
        "«Привет! Честно говоря, понятия не имею, как нам лучше всё организовать завтра утром и проверял ли кто-то расписание. Может, сначала выпьем по чашке кофе и спокойно решим всё шаг за шагом?»",
        "「ねえ、明日の朝これをどう進めたらいいか正直まったくわからなくて、誰かもう予定表を確認したかな？とりあえず軽くコーヒーでも飲んで、みんなと話しながら順番に決めていかない？」"
    },
    {
        "\"Sixteen shiny seashells sat softly beside the calm lake. Every afternoon, Sarah asks Sam if easy warm tea tastes better after a long sunny walk across the grass.\"",
        "„Sieben schnelle Schwalben segeln sanft über den klaren See. Am Samstagabend kocht Sascha eine große Schüssel heiße Suppe mit frischen Kräutern, Salz und süßen Karotten.“",
        "«Seis suaves siluetas pasan despacio sobre el suelo seco cada sábado. Susana siempre sirve té sencillo y sabroso tras salir a pasear bajo el sol sereno.»",
        "« Six cygnes blancs glissent sans souci sur le lac silencieux. Chaque samedi soir, Sophie sert une tasse de thé chaud et sucré après sa promenade sous le soleil. »",
        "«Sei sottili scie argentee scorrono silenziose sul mare sereno. Ogni sera Sara chiede a Stefano se il tè caldo è più buono dopo una lunga passeggiata al sole.»",
        "«Seis cisnes suaves deslizam silenciosos sobre o lago sereno. Toda tarde Sara pergunta se o chá quente fica melhor depois de um passeio calmo sob o sol.»",
        "\"Zestien zilveren schelpen lagen zacht naast het stille meer. Elke zaterdag vraagt Sara of warme thee lekkerder smaakt na een zonnige wandeling over het gras.\"",
        "„Sześć srebrnych sosen szumi spokojnie nad czystym jeziorem. W sobotę Zosia pyta Staszka, czy ciepła herbata smakuje lepiej po spacerze w słońcu.”",
        "«Шесть шустрых синиц спокойно сидели у светлого синего озера. В субботу Саша спрашивает Свету, стал ли чай вкуснее после солнечной прогулки по саду.»",
        "「静かな湖のそばで、さやかな朝露が白く光っています。毎週土曜の午後、さとしとさくらは日差しの道を散歩したあと、温かいお茶をゆっくり楽しみます。」"
    }
};

/* Detail Analytics & Diagnostics extra strings */
static const char *const VGA_MEAS_FMT_PITCH_BEG[VGA_NUM_LANGS] = {
    "Average pitch: %.1f Hz (typical span %.0f–%.0f Hz)",
    "Mittlere Tonhöhe: %.1f Hz (Typisch: %.0f–%.0f Hz)",
    "Tono medio: %.1f Hz (rango típico %.0f–%.0f Hz)",
    "Hauteur moyenne : %.1f Hz (plage %.0f–%.0f Hz)",
    "Tono medio: %.1f Hz (intervallo %.0f–%.0f Hz)",
    "Tom médio: %.1f Hz (faixa %.0f–%.0f Hz)",
    "Gemiddelde toon: %.1f Hz (bereik %.0f–%.0f Hz)",
    "Średni ton: %.1f Hz (zakres %.0f–%.0f Hz)",
    "Средний тон: %.1f Гц (диапазон %.0f–%.0f Гц)",
    "平均音高: %.1f Hz (範囲 %.0f–%.0f Hz)"
};

static const char *const VGA_PILLAR_NAME[5][VGA_NUM_LANGS] = {
    { "1. Voice Pitch (Base Tone / F0)", "1. Stimmlage & Tonhöhe (Grundton F0)", "1. Tono de voz (Frecuencia base F0)", "1. Hauteur de la voix (Fondamentale F0)", "1. Tono della voce (Fondamentale F0)", "1. Altura da voz (Tom base F0)", "1. Stemhoogte (Grondtoon F0)", "1. Wysokość głosu (Ton podstawowy F0)", "1. Высота голоса (Основной тон F0)", "1. 声の高さ・ピッチ (基本周波数 F0)" },
    { "2. Throat & Mouth Resonance (Vocal Tract Size)", "2. Hals- & Mundresonanz (Stimmtrakt-Größe)", "2. Resonancia del tracto vocal", "2. Résonance et taille du conduit vocal", "2. Risonanza e lunghezza del tratto vocale", "2. Ressonância e tamanho do trato vocal", "2. Keel- & mondresonantie (Spraakkanaal)", "2. Rezonans i długość traktu głosowego", "2. Резонанс и размер речевого тракта", "2. 喉と口腔の共鳴（声道サイズ）" },
    { "3. Vowel Brightness & Mouth Opening (F1 & F2)", "3. Vokalfarbe & Mundöffnung (F1 & F2)", "3. Claridad vocálica y apertura (F1 y F2)", "3. Clarté des voyelles et ouverture (F1 & F2)", "3. Chiarezza vocalica e apertura (F1 e F2)", "3. Clareza das vogais e abertura (F1 e F2)", "3. Klinkerhelderheid & mondopening (F1 & F2)", "3. Barwa samogłosek i otwarcie ust (F1 i F2)", "3. Яркость гласных и артикуляция (F1 и F2)", "3. 母音の明るさと口の開き (F1 & F2)" },
    { "4. Voice Softness & Airiness (Vocal Cord Closure)", "4. Stimmweichheit & Hauchigkeit (Stimmlippenschluss)", "4. Suavidad y aire vocal (Cierre glótico)", "4. Douceur et souffle (Fermeture glottique)", "4. Morbidezza e soffio (Chiusura glottica)", "4. Suavidade e soprosidade (Fechamento glótico)", "4. Zachtheid en luchtigheid (Stembandsluiting)", "4. Miękkość i lekkość głosu (Zwarcie fałdów)", "4. Мягкость смыкания связок (H1–H2)", "4. 声の柔らかさ・息成分 (声門閉鎖)" },
    { "5. 'S' & 'SH' Sound Sharpness (Sibilants)", "5. Schärfe der S- & SCH-Laute (Sibilanten)", "5. Agudeza de sonidos 'S' y 'SH' (Sibilantes)", "5. Netteté des sons 'S' et 'CH' (Sifflantes)", "5. Brillantezza di 'S' e 'SC' (Sibilanti)", "5. Nitidez dos sons 'S' e 'X' (Sibilantes)", "5. Scherpte van 'S'- en 'SJ'-klanken (Sibilanten)", "5. Ostrość głosek 'S' i 'SZ' (Sybilanty)", "5. Резкость свистящих «С» и «Ш» (Сибилянты)", "5. サ行・シャ行の子音の鋭さ (歯擦音)" }
};

static const char *const VGA_PILLAR_NORMS[5][VGA_NUM_LANGS] = {
    { "Typical female: ~165-255 Hz | Overlap: ~150-170 Hz | Typical male: ~85-155 Hz",
      "Typisch weiblich: ~165-255 Hz | Übergang: ~150-170 Hz | Typisch männlich: ~85-155 Hz",
      "Femenino típico: ~165-255 Hz | Neutro: ~150-170 Hz | Masculino típico: ~85-155 Hz",
      "Féminin typique : ~165-255 Hz | Neutre : ~150-170 Hz | Masculin typique : ~85-155 Hz",
      "Femminile tipico: ~165-255 Hz | Neutro: ~150-170 Hz | Maschile tipico: ~85-155 Hz",
      "Feminino típico: ~165-255 Hz | Neutro: ~150-170 Hz | Masculino típico: ~85-155 Hz",
      "Typisch vrouwelijk: ~165-255 Hz | Neutraal: ~150-170 Hz | Typisch mannelijk: ~85-155 Hz",
      "Typowy żeński: ~165-255 Hz | Przejściowy: ~150-170 Hz | Typowy męski: ~85-155 Hz",
      "Жен. норма: ~165–255 Гц | Переход: ~150–170 Гц | Муж. норма: ~85–155 Гц",
      "女性標準: ~165-255 Hz | 重複域: ~150-170 Hz | 男性標準: ~85-155 Hz" },
    { "Typical female: ~14.1-15.3 cm (F4 ~4.0 kHz) | Typical male: ~16.5-18.0 cm (F4 ~3.5 kHz)",
      "Typisch weiblich: ~14.1-15.3 cm (F4 ~4.0 kHz) | Typisch männlich: ~16.5-18.0 cm (F4 ~3.5 kHz)",
      "Femenino: ~14.1-15.3 cm (F4 ~4.0 kHz) | Masculino: ~16.5-18.0 cm (F4 ~3.5 kHz)",
      "Féminin : ~14.1-15.3 cm (F4 ~4.0 kHz) | Masculin : ~16.5-18.0 cm (F4 ~3.5 kHz)",
      "Femminile: ~14.1-15.3 cm (F4 ~4.0 kHz) | Maschile: ~16.5-18.0 cm (F4 ~3.5 kHz)",
      "Feminino: ~14.1-15.3 cm (F4 ~4.0 kHz) | Masculino: ~16.5-18.0 cm (F4 ~3.5 kHz)",
      "Vrouwelijk: ~14.1-15.3 cm (F4 ~4.0 kHz) | Mannelijk: ~16.5-18.0 cm (F4 ~3.5 kHz)",
      "Żeński: ~14.1-15.3 cm (F4 ~4.0 kHz) | Męski: ~16.5-18.0 cm (F4 ~3.5 kHz)",
      "Жен. норма: ~14.1–15.3 см (F4 ~4.0 кГц) | Муж.: ~16.5–18.0 см (F4 ~3.5 кГц)",
      "女性標準: ~14.1-15.3 cm (F4 ~4.0 kHz) | 男性標準: ~16.5-18.0 cm (F4 ~3.5 kHz)" },
    { "Female open vowels (>520 Hz) F1: ~680-800 Hz | Male: ~560-650 Hz",
      "Weibliche offene Vokale (>520 Hz) F1: ~680-800 Hz | Männlich: ~560-650 Hz",
      "Vocales abiertas (>520 Hz) F1 fem.: ~680-800 Hz | Masc.: ~560-650 Hz",
      "Voyelles ouvertes (>520 Hz) F1 fém. : ~680-800 Hz | Masc. : ~560-650 Hz",
      "Vocali aperte (>520 Hz) F1 fem.: ~680-800 Hz | Masc.: ~560-650 Hz",
      "Vogais abertas (>520 Hz) F1 fem.: ~680-800 Hz | Masc.: ~560-650 Hz",
      "Open klinkers (>520 Hz) F1 vrouw: ~680-800 Hz | Man: ~560-650 Hz",
      "Otwarte samogłoski (>520 Hz) F1 żeń.: ~680-800 Hz | Męsk.: ~560-650 Hz",
      "Открытые гласные (>520 Гц) F1 жен.: ~680–800 Гц | Муж.: ~560–650 Гц",
      "開母音 (>520 Hz) F1 女性: ~680-800 Hz | 男性: ~560-650 Hz" },
    { "Typical female H1-H2: +3 to +10 dB | Typical male H1-H2: -2 to +3 dB",
      "Typisch weiblich H1-H2: +3 bis +10 dB | Typisch männlich H1-H2: -2 bis +3 dB",
      "Femenino H1-H2: +3 a +10 dB | Masculino H1-H2: -2 a +3 dB",
      "Féminin H1-H2 : +3 à +10 dB | Masculin H1-H2 : -2 à +3 dB",
      "Femminile H1-H2: da +3 a +10 dB | Maschile H1-H2: da -2 a +3 dB",
      "Feminino H1-H2: +3 a +10 dB | Masculino H1-H2: -2 a +3 dB",
      "Vrouwelijk H1-H2: +3 tot +10 dB | Mannelijk H1-H2: -2 tot +3 dB",
      "Żeński H1-H2: +3 do +10 dB | Męski H1-H2: -2 do +3 dB",
      "Жен. H1–H2: +3…+10 дБ | Муж. H1–H2: -2…+3 дБ",
      "女性標準 H1-H2: +3〜+10 dB | 男性標準 H1-H2: -2〜+3 dB" },
    { "Typical female /s/: ~7,000-8,500 Hz | Typical male /s/: ~5,000-6,500 Hz",
      "Typisch weiblich /s/: ~7.000-8.500 Hz | Typisch männlich /s/: ~5.000-6.500 Hz",
      "/s/ femenino: ~7,000-8,500 Hz | /s/ masculino: ~5,000-6,500 Hz",
      "/s/ féminin : ~7 000-8 500 Hz | /s/ masculin : ~5 000-6 500 Hz",
      "/s/ femminile: ~7.000-8.500 Hz | /s/ maschile: ~5.000-6.500 Hz",
      "/s/ feminino: ~7.000-8.500 Hz | /s/ masculino: ~5.000-6.500 Hz",
      "Vrouwelijk /s/: ~7.000-8.500 Hz | Mannelijk /s/: ~5.000-6.500 Hz",
      "Żeńskie /s/: ~7000-8500 Hz | Męskie /s/: ~5000-6500 Hz",
      "Жен. /s/: ~7000–8500 Гц | Муж. /s/: ~5000–6500 Гц",
      "女性 /s/: ~7,000-8,500 Hz | 男性 /s/: ~5,000-6,500 Hz" }
};

/* Pillar [5][band: 0=expl, 1=high(F), 2=mid(N), 3=low(M), 4=na][10 langs] */
static const char *const VGA_PILLAR_MSG[5][5][VGA_NUM_LANGS] = {
    { /* 0 Pitch */
      { "Measures how fast your vocal cords vibrate per second (in Hz). Higher values sound higher-pitched.",
        "Misst, wie schnell die Stimmbänder pro Sekunde schwingen (in Hz). Höhere Werte klingen höher.",
        "Mide cuántas veces vibran las cuerdas vocales por segundo (Hz). Valores más altos suenan más agudos.",
        "Mesure la fréquence de vibration des cordes vocales (en Hz). Plus elle est élevée, plus la voix est aiguë.",
        "Misura quanto velocemente vibrano le corde vocali (in Hz). Valori più alti risultano più acuti.",
        "Mede a velocidade de vibração das pregas vocais (em Hz). Valores maiores soam mais agudos.",
        "Meet hoe snel je stembanden per seconde trillen (in Hz). Hogere waarden klinken hoger.",
        "Mierzy częstotliwość drgań fałdów głosowych (Hz). Wyższe wartości brzmią wyżej.",
        "Измеряет частоту колебаний голосовых связок в секунду (Гц). Выше значение — выше голос.",
        "声帯が1秒間に振動する回数（Hz）を測定します。高いほど高い声になります。" },
      { "Firmly inside the typical adult female pitch range.", "Liegt klar im typischen weiblichen Stimmbereich.", "Claramente en el rango vocal femenino típico.", "Nettement dans la plage vocale féminine typique.", "Chiaramente nell'intervallo vocale femminile tipico.", "Claramente na faixa vocal feminina típica.", "Duidelijk binnen het typisch vrouwelijke bereik.", "Wyraźnie w typowym zakresie głosu żeńskiego.", "Уверенно в типичном женском диапазоне.", "成人女性の標準的な音高範囲にしっかり入っています。" },
      { "Sits in the gender-neutral crossover pitch range (~145-175 Hz).", "Liegt genau im geschlechtsneutralen Übergangsbereich (~145-175 Hz).", "Se sitúa en la zona neutra intermedia (~145-175 Hz).", "Se situe dans la zone neutre intermédiaire (~145-175 Hz).", "Si colloca nella fascia neutra intermedia (~145-175 Hz).", "Situa-se na faixa neutra intermediária (~145-175 Hz).", "Valt precies in het neutrale overgangsgebied (~145-175 Hz).", "Znajduje się w neutralnym paśmie przejściowym (~145-175 Hz).", "Находится в нейтральном переходном диапазоне (~145–175 Гц).", "男女の中間・中立帯域（約145〜175 Hz）に位置しています。" },
      { "Firmly inside the typical adult male pitch range.", "Liegt klar im typischen männlichen Stimmbereich.", "Claramente en el rango vocal masculino típico.", "Nettement dans la plage vocale masculine typique.", "Chiaramente nell'intervallo vocale maschile tipico.", "Claramente na faixa vocal masculina típica.", "Duidelijk binnen het typisch mannelijke bereik.", "Wyraźnie w typowym zakresie głosu męskiego.", "Уверенно в типичном мужском диапазоне.", "成人男性の標準的な音高範囲にしっかり入っています。" },
      { "N/A", "k.A.", "N/D", "N/D", "N/D", "N/D", "n.v.t.", "b.d.", "Н/Д", "N/A" }
    },
    { /* 1 VTL */
      { "Estimates the physical length of your throat and mouth space (like cello vs. violin size). Shorter tracts sound brighter.",
        "Schätzt die Größe des Resonanzraums in Hals und Mund (wie Violine vs. Cello). Ein kürzerer Trakt klingt heller.",
        "Estima el tamaño del espacio en garganta y boca. Un tracto más corto produce un timbre más brillante.",
        "Estime la longueur de la gorge et de la bouche. Un conduit plus court produit un timbre plus clair.",
        "Stima la lunghezza dello spazio tra gola e bocca. Un tratto più corto suona più brillante.",
        "Estima o tamanho da garganta e boca. Um trato mais curto soa mais brilhante.",
        "Schat de lengte van keel en mondholte. Een korter spraakkanaal klinkt helderder.",
        "Szacuje długość przestrzeni gardła i ust. Krótszy trakt głosowy brzmi jaśniej.",
        "Оценивает длину речевого тракта (горло + рот). Короткий тракт даёт более светлый тембр.",
        "喉と口腔の長さ（楽器のサイズのようなもの）を推定します。短いほど明るい響きになります。" },
      { "Shorter vocal tract and brighter upper resonances typical of female anatomy.", "Kürzerer Stimmtrakt und hellere Oberton-Resonanz (typisch weiblich).", "Tracto vocal más corto y resonancia brillante (típico femenino).", "Conduit vocal plus court et résonance claire (typique féminin).", "Tratto vocale più corto e risonanze brillanti (tipico femminile).", "Trato vocal mais curto e ressonância brilhante (típico feminino).", "Korter spraakkanaal en heldere resonantie (typisch vrouwelijk).", "Krótszy trakt i jaśniejszy rezonans (typowo żeński).", "Короткий тракт и яркий резонанс, характерные для женского голоса.", "女性に典型的な短い声道と明るい高次共鳴です。" },
      { "Intermediate resonance sitting near the female/male overlap zone (~15.5-16.3 cm).", "Mittlere Resonanz genau im Überschneidungsbereich (~15.5-16.3 cm).", "Resonancia intermedia en la zona neutra (~15.5-16.3 cm).", "Résonance intermédiaire dans la zone de chevauchement (~15.5-16.3 cm).", "Risonanza intermedia nella zona di sovrapposizione (~15.5-16.3 cm).", "Ressonância intermediária na faixa neutra (~15.5-16.3 cm).", "Gemiddelde resonantie precies in het overlapgebied (~15.5-16.3 cm).", "Pośredni rezonans w strefie nakładania (~15.5-16.3 cm).", "Промежуточный резонанс в нейтральной зоне (~15.5–16.3 см).", "男女の中立重複域（約15.5〜16.3 cm）の共鳴です。" },
      { "Longer vocal tract and warmer/deeper resonances typical of male anatomy.", "Längerer Stimmtrakt und tiefere, wärmere Resonanz (typisch männlich).", "Tracto vocal más largo y resonancia profunda (típico masculino).", "Conduit vocal plus long et résonance chaude (typique masculin).", "Tratto vocale più lungo e risonanza calda (tipico maschile).", "Trato vocal mais longo e ressonância grave (típico masculino).", "Langer spraakkanaal en warmere resonantie (typisch mannelijk).", "Dłuższy trakt i głębszy rezonans (typowo męski).", "Более длинный тракт и глубокий резонанс (характерно для мужского голоса).", "男性に典型的な長い声道と落ち着いた深い共鳴です。" },
      { "Not enough clean vowel sounds to measure throat resonance reliably.", "Zu wenige klare Vokale zur sicheren Bestimmung der Halsresonanz.", "No hay suficientes vocales claras para medir la resonancia.", "Pas assez de voyelles claires pour mesurer la résonance.", "Troppo poche vocali chiare per misurare la risonanza.", "Poucas vogais claras para medir a ressonância.", "Te weinig zuivere klinkers om de resonantie betrouwbaar te meten.", "Za mało wyraźnych samogłosek do pomiaru rezonansu.", "Недостаточно чистых гласных для надёжной оценки резонанса.", "明瞭な母音が不足しているため声道共鳴を測定できませんでした。" }
    },
    { /* 2 Vowel */
      { "Looks at how open vowels like 'ah' (F1) and bright front vowels like 'ee' (F2) resonate inside the mouth.",
        "Prüft, wie offen tiefe Vokale wie 'A' (F1) und hellere Vokale wie 'I/E' (F2) im Mundraum klingen.",
        "Analiza la apertura y el brillo de las vocales (F1 y F2) dentro de la boca.",
        "Analyse l'ouverture et la clarté des voyelles (F1 et F2) dans la bouche.",
        "Esamina l'apertura e la brillantezza delle vocali (F1 e F2) in bocca.",
        "Examina a abertura e o brilho das vogais (F1 e F2) na boca.",
        "Bekijkt hoe open en helder klinkers (F1 & F2) in de mond klinken.",
        "Bada otwarcie i jasność samogłosek (F1 i F2) w jamie ustnej.",
        "Оценивает открытость и яркость гласных звуков (F1 и F2).",
        "口の開き（F1）や前舌母音の明るさ（F2）が口腔内でどう響くかを測定します。" },
      { "Brighter/wider vowel resonances matching typical female scaling.", "Hellere/offenere Vokalresonanzen passend zu weiblicher Stimmgebung.", "Resonancias vocálicas brillantes y abiertas (escala femenina).", "Résonances vocaliques plus claires et ouvertes (typiques féminines).", "Risonanze vocaliche più chiare e aperte (scala femminile).", "Ressonâncias vocálicas mais claras e abertas (padrão feminino).", "Heldere/openere klinkerresonantie passend bij vrouwenstemmen.", "Jaśniejszy rezonans samogłosek typowy dla głosu żeńskiego.", "Более светлая и открытая артикуляция гласных (женский тип).", "女性に見られる明るく開いた母音共鳴です。" },
      { "Vowel resonances sit near the male/female overlap area.", "Vokalresonanzen liegen im neutralen Übergangsbereich.", "Las vocales se ubican en la zona neutra intermedia.", "Les voyelles se trouvent dans la zone neutre intermédiaire.", "Le risonanze vocaliche si trovano nella fascia neutra.", "As vogais ficam na faixa neutra intermediária.", "Klinkerresonantie ligt in het neutrale overgangsgebied.", "Samogłoski w neutralnym obszarze pośrednim.", "Гласные расположены в нейтральной зоне.", "男女の中間付近の母音共鳴です。" },
      { "Deeper/more compact vowel resonances matching typical male scaling.", "Tiefere/kompaktere Vokalresonanzen passend zu männlicher Stimmgebung.", "Resonancias vocálicas más compactas y graves (escala masculina).", "Résonances vocaliques plus compactes et graves (typiques masculines).", "Risonanze vocaliche più compatte e scure (scala maschile).", "Ressonâncias vocálicas mais compactas e graves (padrão masculino).", "Diepere/compactere klinkerresonantie passend bij mannenstemmen.", "Głębszy rezonans samogłosek typowy dla głosu męskiego.", "Более компактная и низкая артикуляция гласных (мужской тип).", "男性に見られる深く落ち着いた母音共鳴です。" },
      { "Too few open or front vowels detected in this clip.", "Zu wenige deutliche Vokale in dieser Aufnahme erkannt.", "Muy pocas vocales claras detectadas en este clip.", "Trop peu de voyelles détectées dans cet extrait.", "Troppe poche vocali rilevate in questa clip.", "Poucas vogais claras detectadas neste áudio.", "Te weinig duidelijke klinkers herkend in deze opname.", "Zbyt mało wyraźnych samogłosek w nagraniu.", "В записи недостаточно отчётливых гласных.", "この録音では十分な母音が検出されませんでした。" }
    },
    { /* 3 Glottal */
      { "Measures how gently or firmly the vocal cords close (H1-H2). Female voices typically have a softer, slightly airier closure.",
        "Misst, wie weich oder kräftig die Stimmbänder schließen (H1-H2). Weibliche Stimmen klingen oft etwas weicher.",
        "Mide si las cuerdas vocales cierran suave o firmemente (H1-H2). Las voces femeninas suelen sonar más suaves.",
        "Mesure la douceur ou fermeté de fermeture des cordes vocales (H1-H2). Les voix féminines sont souvent plus douces.",
        "Misura la morbidezza della chiusura delle corde vocali (H1-H2). Le voci femminili sono spesso più morbide.",
        "Mede a suavidade ou firmeza do fechamento das pregas vocais (H1-H2).",
        "Meet hoe zacht of krachtig de stembanden sluiten (H1-H2).",
        "Mierzy miękkość lub siłę zwarcia fałdów głosowych (H1-H2).",
        "Измеряет мягкость или плотность смыкания голосовых связок (H1–H2).",
        "声帯の閉じ方の柔らかさ・息混じり度合い（H1-H2）を測ります。女性は柔らかい傾向があります。" },
      { "Softer, gentler vocal cord closure typical of female speech.", "Weicherer, leicht luftiger Stimmlippenschluss (typisch weiblich).", "Cierre glótico suave típico del habla femenina.", "Fermeture glottique douce typique des voix féminines.", "Chiusura glottica morbida tipica del parlato femminile.", "Fechamento glótico suave típico da fala feminina.", "Zachtere stembandsluiting (typisch vrouwelijk).", "Miękkie zwarcie fałdów typowe dla głosu żeńskiego.", "Мягкое смыкание связок, характерное для женской речи.", "女性の話声に典型的な柔らかい声門閉鎖です。" },
      { "Balanced glottal softness near the neutral midpoint.", "Ausgeglichene Stimmweichheit nahe dem neutralen Mittelpunkt.", "Suavidad glótica equilibrada cerca del punto neutro.", "Douceur glottique équilibrée près du point neutre.", "Morbidezza glottica equilibrata vicino al punto neutro.", "Suavidade glótica equilibrada perto do ponto neutro.", "Gebalanceerde zachtheid rond het neutrale midden.", "Zrównoważona miękkość głosu blisko środka.", "Сбалансированная мягкость смыкания в нейтральной зоне.", "中立点付近のバランスの取れた声門閉鎖です。" },
      { "Firmer, brassier vocal cord closure typical of modal male speech.", "Kräftigerer, obertonreicher Stimmlippenschluss (typisch männlich).", "Cierre glótico más firme típico del habla masculina.", "Fermeture glottique plus ferme typique des voix masculines.", "Chiusura glottica più decisa tipica del parlato maschile.", "Fechamento glótico mais firme típico da fala masculina.", "Stevigere stembandsluiting (typisch mannelijk).", "Mocniejsze zwarcie fałdów typowe dla głosu męskiego.", "Плотное, насыщенное обертонами смыкание (мужской тип).", "男性の話し声に典型的なしっかりした声門閉鎖です。" },
      { "Not enough steady harmonic frames to measure voice softness.", "Nicht genügend ruhige Vokalabschnitte für diese Messung.", "Faltan segmentos estables para medir la suavidad vocal.", "Pas assez de segments harmoniques stables pour cette mesure.", "Pochi segmenti armonici stabili per questa misura.", "Faltam trechos harmônicos estáveis para esta medição.", "Te weinig stabiele segmenten om zachtheid te meten.", "Za mało stabilnych ramek do pomiaru miękkości.", "Недостаточно стабильных участков для оценки мягкости.", "安定した倍音区間が不足しているため計測できませんでした。" }
    },
    { /* 4 Sibilant */
      { "Measures how high-pitched crisp 'S' sounds are. Smaller front mouth spaces push 'S' energy to higher frequencies.",
        "Misst die Tonhöhe scharfer 'S'-Laute. Ein kleinerer vorderer Mundraum erzeugt hellere, höhere S-Frequenzen.",
        "Mide lo agudos que suenan los sonidos 'S'. Un espacio frontal pequeño eleva su frecuencia.",
        "Mesure la brillance des sons 'S'. Un espace buccal avant plus petit pousse l'énergie vers les aigus.",
        "Misura quanto sono acuti i suoni 'S'. Uno spazio anteriore più piccolo spinge l'energia più in alto.",
        "Mede quão agudos são os sons de 'S'. Um espaço frontal menor eleva a frequência.",
        "Meet hoe helder 'S'-klanken zijn. Een kleinere voorkamer duwt 'S'-energie omhoog.",
        "Mierzy wysokość brzmienia spółgłosek 'S'. Mniejsza przestrzeń z przodu ust podnosi częstotliwość.",
        "Измеряет высоту шипящих/свистящих звуков «С» (зависит от размера передней части рта).",
        "サ行（'S'や'SH'）の鋭さ・高周波成分を測定します。口腔前部が小さいほど高くなります。" },
      { "Bright, high-frequency 'S' sharpness (>7 kHz) typical of female speakers.", "Helle, hochfrequente S-Schärfe (>7 kHz) passend zu weiblicher Artikulation.", "Sibilantes brillantes (>7 kHz) típicas de voces femeninas.", "Sifflantes brillantes (>7 kHz) typiques des voix féminines.", "Sibilanti brillanti (>7 kHz) tipiche delle voci femminili.", "Sibilantes brilhantes (>7 kHz) típicas de vozes femininas.", "Heldere 'S'-klank (>7 kHz) typisch voor vrouwen.", "Jasne spółgłoski 'S' (>7 kHz) typowe dla kobiet.", "Звонкие высокочастотные «С» (>7 кГц), характерные для женщин.", "女性に見られる明るく鋭いサ行（>7 kHz）です。" },
      { "Neutral 'S' frequency center (around 6.0-7.0 kHz).", "Neutrale S-Frequenz im Mittelbereich (~6.000-7.000 Hz).", "Centro de sibilantes neutro (~6.0-7.0 kHz).", "Fréquence neutre des 'S' (environ 6,0-7,0 kHz).", "Centro frequenze 'S' neutro (circa 6.0-7.0 kHz).", "Frequência neutra de 'S' (~6,0-7,0 kHz).", "Neutrale 'S'-frequentie (rond 6,0-7,0 kHz).", "Neutralne centrum 'S' (~6,0-7,0 kHz).", "Нейтральная частота «С» (~6.0–7.0 кГц).", "中立域のサ行周波数（約6.0〜7.0 kHz）です。" },
      { "Lower, softer 'S' resonance (<6 kHz) typical of male speakers.", "Tiefere, weichere S-Betonung (<6 kHz) passend zu männlicher Artikulation.", "Sibilantes más graves y suaves (<6 kHz) típicas masculinas.", "Sifflantes plus graves et douces (<6 kHz) typiques masculines.", "Sibilanti più morbide e basse (<6 kHz) tipiche maschili.", "Sibilantes mais graves e suaves (<6 kHz) típicas masculinas.", "Lagere, zachtere 'S'-klank (<6 kHz) typisch voor mannen.", "Niższy, łagodniejszy dźwięk 'S' (<6 kHz) typowy dla mężczyzn.", "Более низкие и мягкие «С» (<6 кГц), характерные для мужчин.", "男性に見られる低めで柔らかいサ行（<6 kHz）です。" },
      { "No clear 'S' consonants detected in this clip; Pillar 5 weight set to 0%.", "Keine deutlichen 'S'-Laute in der Aufnahme erkannt; Gewichtung auf 0% gesetzt.", "No se detectaron consonantes 'S' claras; el peso se fijó en 0%.", "Aucune consonne 'S' claire détectée ; poids fixé à 0 %.", "Nessuna consonante 'S' rilevata chiaramente; peso impostato a 0%.", "Nenhuma consoante 'S' clara detectada; peso definido em 0%.", "Geen duidelijke 'S'-klanken gedetecteerd; gewicht ingesteld op 0%.", "Brak wyraźnych głosek 'S'; waga ustawiona na 0%.", "Чёткие звуки «С» не обнаружены; вес равен 0%.", "明確なサ行（S）子音が検出されなかったため、重みは0%に設定されました。" }
    }
};

static const char *const VGA_PILLAR_SIB_LOW_BW[VGA_NUM_LANGS] = {
    "Audio high-frequency bandwidth is below 9.2 kHz (microphone or codec roll-off), so 'S' sharpness is excluded (0% weight).",
    "Hochfrequenz-Bandbreite unter 9,2 kHz (Mikrofon- oder Codec-Filter), daher wird die S-Schärfe nicht gewichtet (0%).",
    "El ancho de banda de alta frecuencia es menor a 9,2 kHz; la nitidez de 'S' se excluye (peso 0%).",
    "La bande passante haute fréquence est inférieure à 9,2 kHz ; la brillance des 'S' est exclue (poids 0 %).",
    "Banda ad alta frequenza inferiore a 9,2 kHz; nitidezza 'S' esclusa (peso 0%).",
    "Largura de banda de alta frequência abaixo de 9,2 kHz; nitidez do 'S' excluída (peso 0%).",
    "Hoge-frequentiebandbreedte onder 9,2 kHz; 'S'-scherpte uitgesloten (0% gewicht).",
    "Pasmo wysokich częstotliwości poniżej 9,2 kHz; ostrość 'S' pominięta (waga 0%).",
    "Полоса высоких частот ниже 9,2 кГц (фильтр микрофона/кодека); оценка «С» отключена (вес 0%).",
    "高域帯域幅が 9.2 kHz 未満のため、サ行の鋭さ評価は除外されました（重み 0%）。"
};

/* Concise Beginner Summary Templates [10 languages] */
static const char *const VGA_SUM_LINE1[VGA_NUM_LANGS] = {
    "Bottom line: This voice scores %.1f%% Female and %.1f%% Male (%s — %s).",
    "Ergebnis: Diese Stimme wird zu %.1f%% als weiblich und zu %.1f%% als männlich eingestuft (%s — %s).",
    "Resultado: Esta voz marca %.1f%% Femenino y %.1f%% Masculino (%s — %s).",
    "Bilan : Cette voix obtient %.1f%% Féminin et %.1f%% Masculin (%s — %s).",
    "Risultato: Questa voce segna %.1f%% Femminile e %.1f%% Maschile (%s — %s).",
    "Resultado: Esta voz pontua %.1f%% Feminino e %.1f%% Masculino (%s — %s).",
    "Resultaat: Deze stem scoort %.1f%% Vrouwelijk en %.1f%% Mannelijk (%s — %s).",
    "Wynik: Ten głos uzyskał %.1f%% Żeński i %.1f%% Męski (%s — %s).",
    "Итог: голос оценён на %.1f%% женский и %.1f%% мужской (%s — %s).",
    "判定結果：女性 %.1f%% / 男性 %.1f%%（%s — %s）。"
};
static const char *const VGA_SUM_PITCH_FMT[VGA_NUM_LANGS] = {
    "\n• Voice Pitch: Average speaking pitch is %.0f Hz (%s).",
    "\n• Tonhöhe: Die mittlere Sprechtonhöhe liegt bei %.0f Hz (%s).",
    "\n• Tono de voz: El tono medio es %.0f Hz (%s).",
    "\n• Hauteur vocale : La moyenne est de %.0f Hz (%s).",
    "\n• Tono vocale: Il tono medio è %.0f Hz (%s).",
    "\n• Tom de voz: A média de fala é %.0f Hz (%s).",
    "\n• Toonhoogte: Gemiddelde spreekhoogte is %.0f Hz (%s).",
    "\n• Wysokość głosu: Średni ton wynosi %.0f Hz (%s).",
    "\n• Высота тона: средняя частота речи %.0f Гц (%s).",
    "\n• 声の高さ：平均ピッチは %.0f Hz（%s）。"
};
static const char *const VGA_SUM_VTL_FMT[VGA_NUM_LANGS] = {
    "\n• Throat Resonance: Estimated vocal tract length is ~%.1f cm (%s).",
    "\n• Klangkörper: Geschätzter Stimmtrakt von ca. %.1f cm (%s).",
    "\n• Resonancia vocal: Longitud estimada de ~%.1f cm (%s).",
    "\n• Résonance vocale : Conduit vocal estimé à ~%.1f cm (%s).",
    "\n• Risonanza vocale: Tratto vocale stimato ~%.1f cm (%s).",
    "\n• Ressonância vocal: Trato vocal estimado em ~%.1f cm (%s).",
    "\n• Keelresonantie: Geschatte lengte ca. %.1f cm (%s).",
    "\n• Rezonans gardła: Szacowana długość traktu ~%.1f cm (%s).",
    "\n• Резонанс тракта: оценочная длина ~%.1f см (%s).",
    "\n• 声道共鳴：推定声道長は約 %.1f cm（%s）。"
};

static const char *const VGA_SUM_CLUES_PFX[VGA_NUM_LANGS] = {
    "\n• Supporting Clues: ", "\n• Weitere Stimmmerkmale: ", "\n• Pistas adicionales: ", "\n• Indices complémentaires : ",
    "\n• Altri indizi: ", "\n• Sinais adicionais: ", "\n• Aanvullende kenmerken: ", "\n• Dodatkowe cechy: ",
    "\n• Дополнительно: ", "\n• その他の特徴："
};
static const char *const VGA_JOIN_AND[VGA_NUM_LANGS] = {
    " and ", " sowie ", " y ", " et ", " e ", " e ", " en ", " i ", " и ", "・"
};

/* Localized key coaching templates for li >= 2 (en=0 and de=1 use full rich versions in vga_coaching.h)
   Slots: 0..2 = F(pitch,vtl,vowel), 3..5 = M(pitch,vtl,vowel), 6..8 = NB(pitch,vtl,vowel), 9..11 = Strength variants */
static const char *const VGA_COACH_TR[12][VGA_NUM_LANGS - 2][3] = {
    /* Slot 0: Female Pitch Raise (title, what_to_do, ex_steps) */
    {
        { "Subir tono base y finales de frase", "Eleva ligeramente tu tono conversacional hacia 185–230 Hz y sostén los finales por encima de 165 Hz.", "Tararea 'Mmm' cerca de G3 (~196 Hz) y pasa suavemente a una frase corta manteniendo el tono estable." },
        { "Élever la hauteur de base et les fins de phrase", "Relevez votre hauteur vers 185–230 Hz et gardez les fins de phrase au-dessus de 165 Hz sans relâcher.", "Fredonnez doucement 'Mmm' autour de Sol3 (~196 Hz), puis enchaînez avec une phrase courte." },
        { "Alzare il tono base e i finali di frase", "Porta la voce verso 185–230 Hz sostenendo la fine delle frasi sopra 165 Hz.", "Canticchia piano 'Mmm' intorno a Sol3 (~196 Hz) e passa a una frase breve mantenendo l'altezza." },
        { "Elevar o tom base e finais de frase", "Suba sua média vocal para 185–230 Hz e sustente o final das frases acima de 165 Hz.", "Faça um 'Mmm' suave em G3 (~196 Hz) e emende em uma frase curta sem deixar cair o fim." },
        { "Verhoog basistoonhoogte en zinseinden", "Breng je spreektoon naar 185–230 Hz en houd zinseinden boven 165 Hz.", "Neurie zacht 'Mmm' rond G3 (~196 Hz) en ga vloeiend over in een korte zin." },
        { "Podnieś ton podstawowy i końce zdań", "Podnieś średnią wysokość głosu do 185–230 Hz i utrzymuj końcówki zdań powyżej 165 Hz.", "Zanuć delikatnie 'Mmm' na G3 (~196 Hz), a potem płynnie przejdź do krótkiego zdania." },
        { "Повысьте базовый тон и окончания фраз", "Поднимите разговорную высоту к 185–230 Гц и удерживайте концы фраз выше 165 Гц.", "Мягко пропойте «Ммм» на ноте Соль3 (~196 Гц) и плавно перейдите в короткую фразу без падения." },
        { "基本ピッチと文末の音高を上げる", "話し声の中心を185〜230 Hzへ少し上げ、文末が165 Hz以下に下がらないよう支えましょう。", "G3（約196 Hz）付近で優しく「んー」とハミングし、そのまま短い文につなげて練習します。" }
    },
    /* Slot 1: Female VTL Brighten */
    {
        { "Aclarar la resonancia del tracto vocal", "Reduce ligeramente el espacio en la garganta llevando la voz hacia adelante para un timbre más claro.", "Jadea suave como un perrito pequeño y mantén esa sensación alta al hablar." },
        { "Éclaircir la résonance du conduit vocal", "Réduisez légèrement l'espace arrière en plaçant le son vers l'avant pour plus de clarté.", "Haletez doucement comme un petit chiot, puis gardez ce placement haut et léger en parlant." },
        { "Schiarire la risonanza del tratto vocale", "Riduci leggermente lo spazio nella gola portando la risonanza più in avanti.", "Ansima piano come un cagnolino per sentire la laringe salire, poi parla da quella posizione." },
        { "Clarear a ressonância do trato vocal", "Reduza levemente o espaço na garganta trazendo o som para frente com leveza.", "Faça o som suave de um cachorrinho ofegante e fale mantendo essa ressonância mais alta." },
        { "Verhelder de keel- en mondresonantie", "Maak de ruimte achter in de keel iets kleiner en plaats het geluid licht naar voren.", "Hijg zachtjes als een klein hondje en spreek direct vanuit die lichte, hoge positie." },
        { "Rozjaśnij rezonans traktu głosowego", "Lekko zmniejsz przestrzeń w gardle i przenieś rezonans bardziej do przodu jamy ustnej.", "Zrób lekki dźwięk jak mały szczeniak, a potem mów spokojnie z tej wyższej pozycji." },
        { "Осветлите резонанс речевого тракта", "Слегка уменьшите объём задней части глотки и направьте звук вперёд, избегая грудного гула.", "Сделайте лёгкое дыхание «хэ-хэ», ощущая лёгкое приподнимание гортани, и переходите к речи." },
        { "声道の共鳴を明るく前方に集める", "喉の奥の空間をわずかに狭め、胸声ではなく口の前方に響きを集めると明るく聞こえます。", "子犬の息遣いのように軽く「ヘッヘッ」と発声し、その高い位置を保ったまま発話します。" }
    },
    /* Slot 2: Female Vowel Placement */
    {
        { "Adelantar vocales y suavizar la apertura", "Lleva la lengua un poco más adelante y arriba en vocales abiertas (F1/F2) con labios relajados.", "Repite despacio 'Ni-Na-Ni' sintiendo la lengua alta y adelantada en modo en vivo." },
        { "Avancer les voyelles et éclaircir l'ouverture", "Placez la langue légèrement plus haut et vers l'avant sur les voyelles ouvertes sans tendre les lèvres.", "Répétez 'Ni-Na-Ni' en direct en gardant la langue ancrée vers l'avant." },
        { "Avanzare le vocali per maggiore brillantezza", "Mantieni il dorso della lingua più alto e avanzato sulle vocali aperte (F1/F2) con un lieve sorriso rilassato.", "Esercitati lentamente con 'Ni-Na-Ni' mantenendo l'appoggio anteriore." },
        { "Adiantar vogais e clarear a abertura", "Mantenha a língua mais alta e à frente nas vogais abertas com um leve meio-sorriso relaxado.", "Repita devagar 'Ni-Na-Ni' sentindo o ponto alto da língua no palato." },
        { "Klinkers naar voren en helderder vormen", "Houd de tong iets hoger en verder naar voren bij open klinkers met ontspannen, licht gespreide lippen.", "Oefen rustig 'Nie-Naa-Nie' en houd dat voorste anker vast." },
        { "Przesuń samogłoski do przodu jamy ustnej", "Utrzymuj język nieco wyżej i bardziej z przodu na otwartych samogłoskach przy lekkim, luźnym uśmiechu.", "Powtarzaj powoli 'Ni-Na-Ni', zachowując przednie ułożenie języka." },
        { "Выведите артикуляцию гласных вперёд", "Приподнимите спинку языка чуть выше и ближе к передней части нёба с лёгкой расслабленной улыбкой.", "Медленно произносите «Ни-На-Ни», сохраняя переднее положение языка." },
        { "母音の調音位置を前にして明るくする", "舌をやや高く前方に保ち、力を抜いたわずかな笑顔で開母音（F1/F2）を響かせましょう。", "「ニー・ナー・ニー」とゆっくり発音し、前寄りの舌の位置を保ちます。" }
    },
    /* Slot 3: Male Pitch Lower */
    {
        { "Bajar el tono base hacia el registro de pecho", "Deja que tu tono descanse relajado en 100–132 Hz al exhalar, sin forzar la garganta.", "Coloca una mano en el pecho, suspira un 'Mmm' grave (~115 Hz) y di una frase con final descendente." },
        { "Abaisser la hauteur vers la voix de poitrine", "Laissez votre voix descendre naturellement vers 100–132 Hz sans forcer sur le larynx.", "Posez une main sur la poitrine, soupirez un 'Mmm' grave (~115 Hz) puis parlez calmement." },
        { "Abbassare il tono verso il registro di petto", "Lascia scendere la voce in modo rilassato verso 100–132 Hz senza spingere la gola.", "Appoggia una mano sul petto, sospira un 'Mmm' grave (~115 Hz) e pronuncia frasi calme." },
        { "Baixar o tom base para a voz de peito", "Deixe seu tom assentar de forma relaxada em 100–132 Hz ao expirar, sem forçar.", "Coloque a mão no peito, solte um 'Mmm' grave (~115 Hz) e fale com finais firmes." },
        { "Verlaag de grondtoon richting borststem", "Laat je stem ontspannen zakken naar 100–132 Hz bij het uitademen zonder te knijpen.", "Leg een hand op je borst, zucht een diepe 'Mmm' (~115 Hz) en spreek rustig door." },
        { "Obniż ton podstawowy do rejestru piersiowego", "Pozwól głosowi swobodnie opaść do 100–132 Hz na wydechu, bez napinania gardła.", "Połóż dłoń na klatce piersiowej, westchnij niskie 'Mmm' (~115 Hz) i mów spokojnie." },
        { "Снизьте высоту тона в грудной регистр", "Позвольте голосу спокойно опуститься к 100–132 Гц на расслабленном выдохе без давления.", "Положите руку на грудь, протяните низкое «Ммм» (~115 Гц) и плавно перейдите к фразе." },
        { "基本ピッチを落ち着いた胸声域へ下げる", "喉を締め付けず息を吐きながら、楽に100〜132 Hz付近の胸の響きへトーンを落ち着かせましょう。", "胸に手を当てて「んー」（約115 Hz）の響きを感じながら、語尾を下げて短く話します。" }
    },
    /* Slot 4: Male VTL Deepen */
    {
        { "Ampliar la garganta para una resonancia profunda", "Relaja la mandíbula y abre suavemente la parte trasera de la garganta para lograr un timbre más grave.", "Inhala como al inicio de un bostezo y pronuncia despacio 'Oh — todo bien' manteniendo la apertura." },
        { "Ouvrir l'arrière-gorge pour plus de profondeur", "Détendez la mâchoire et élargissez l'arrière de la gorge pour abaisser les formants.", "Inspirez comme un début de bâillement et prononcez calmement 'Oh — tout va bien'." },
        { "Ampliare la gola per una risonanza calda", "Rilassa la mascella e apri la parte posteriore della gola come all'inizio di uno sbadiglio.", "Inspira dolcemente sbadigliando e pronuncia lentamente 'Oh — tutto bene'." },
        { "Ampliar a garganta para ressonância mais funda", "Relaxe o maxilar e abra o fundo da garganta como no início de um bocejo para aprofundar a voz.", "Inspire como quem vai bocejar e diga calmamente 'Oh — tudo certo' mantendo a amplitude." },
        { "Vergroot de keelruimte voor diepere resonantie", "Ontspan de kaak en open de achterkant van de keel lichtjes zoals bij het begin van een geeuw.", "Adem rustig in als een geeuw en spreek langzaam vanuit die ruime keelpositie." },
        { "Poszerz gardło dla głębszego rezonansu", "Rozluźnij szczękę i lekko otwórz tylną część gardła (jak na początku ziewnięcia).", "Weź spokojny oddech jak przed ziewnięciem i wypowiedz powoli 'Oh — wszystko jasne'." },
        { "Расширьте глотку для более глубокого тембра", "Расслабьте челюсть и мягко откройте заднюю стенку горла, как в начале зевка.", "Вдохните как при лёгком зевке и спокойно произнесите «О — всё отлично», сохраняя объём." },
        { "喉の空間を広げて深い共鳴を作る", "顎の力を抜き、あくびの出始めのように喉の奥を広げることで落ち着いた深い響きが得られます。", "軽くあくびをするように息を吸い、喉を広げたままゆっくり「オー」と発声します。" }
    },
    /* Slot 5: Male Vowel Grounding */
    {
        { "Asentar vocales y relajar la comisura labial", "Evita estirar los labios en sonrisa; deja los labios neutros y la lengua más relajada para vocales más oscuras.", "Pronuncia despacio con mandíbula suelta 'U — O — A' manteniendo un timbre cálido en el centro de la boca." },
        { "Assombrir les voyelles avec des lèvres neutres", "Évitez d'étirer les lèvres en souriant ; laissez la langue reculer légèrement pour des voyelles plus chaudes.", "Prononcez calmement 'Ou — O — A' avec la mâchoire détendue et les lèvres neutres." },
        { "Rilassare la posizione di labbra e vocali", "Evita di tendere le labbra in un sorriso largo; mantieni labbra neutre e lingua rilassata per vocali più piene.", "Pronuncia lentamente 'U — O — A' mantenendo un suono caldo al centro della bocca." },
        { "Aprofundar vogais e relaxar a abertura labial", "Evite esticar os lábios em sorriso; mantenha lábios neutros e língua mais baixa para vogais mais escuras.", "Fale devagar com maxilar solto: 'U — Ô — Á', sentindo o som cheio e grave." },
        { "Klinkers rustiger en donkerder vormen", "Trek de mondhoeken niet breed; laat de lippen neutraal en de tong iets lager rusten voor vollere klinkers.", "Spreek langzaam met ontspannen kaak: 'Oe — Oo — Aa' zonder scherpe klank." },
        { "Obniż barwę samogłosek i rozluźnij usta", "Nie rozciągaj kącików ust w uśmiechu; utrzymuj neutralne wargi i luźny język nieco głębiej w ustach.", "Wymawiaj powoli przy luźnej szczęce: 'U — O — A', zachowując ciepłe brzmienie." },
        { "Углубите гласные и расслабьте губы", "Не растягивайте губы в широкой улыбке; удерживайте нейтральные губы и более спокойное положение языка.", "Медленно проговаривайте «У — О — А» со свободной челюстью для тёплой окраски гласных." },
        { "口角を緩めて落ち着いた深い母音を作る", "唇を横に引きすぎず自然な丸みを保ち、舌を少し後ろ・低めに置いて深みのある母音にしましょう。", "顎の力を抜いて「ウー・オー・アー」とゆっくり発声し、重心を低く保ちます。" }
    },
    /* Slot 6: NB Pitch Adjustment */
    {
        { "Centrar el tono en la zona neutra (145–175 Hz)", "Ajusta suavemente tu tono medio hacia el rango intermedio de 145–175 Hz para lograr equilibrio.", "Tararea 'Mmm' en 155–165 Hz y habla mirando que la línea se mantenga en la banda central." },
        { "Centrer la hauteur dans la zone neutre (145–175 Hz)", "Placez votre voix dans la bande équilibrée de 145–175 Hz pour un rendu naturellement neutre.", "Fredonnez 'Mmm' autour de 155–165 Hz et gardez la courbe dans la bande centrale." },
        { "Centrare il tono nella fascia neutra (145–175 Hz)", "Porta il tono medio nella fascia equilibrata 145–175 Hz senza sforzare la gola.", "Canticchia 'Mmm' intorno a 155–165 Hz mantenendo la curva nella fascia centrale." },
        { "Centralizar o tom na faixa neutra (145–175 Hz)", "Ajuste seu tom médio para a faixa equilibrada de 145–175 Hz sem tensão.", "Faça 'Mmm' em 155–165 Hz e fale observando a linha permanecer na faixa central." },
        { "Centreer toonhoogte in de neutrale zone (145–175 Hz)", "Breng je basistoon rustig naar het evenwichtige midden van 145–175 Hz.", "Neurie 'Mmm' rond 155–165 Hz en houd de lijn in de middelste zone." },
        { "Wyśrodkuj ton w paśmie neutralnym (145–175 Hz)", "Ustabilizuj swój głos w neutralnym zakresie 145–175 Hz bez nadmiernego wysiłku.", "Zanuć 'Mmm' około 155–165 Hz i utrzymuj wykres w środkowej strefie." },
        { "Центрируйте высоту в нейтральной зоне (145–175 Гц)", "Удерживайте комфортный средний тон в диапазоне 145–175 Гц для сбалансированного звучания.", "Спойте «Ммм» на частоте ~155–165 Гц и говорите, следя за жёлтой полосой на графике." },
        { "ピッチを中立域（145〜175 Hz）に合わせる", "無理なく聞き取りやすい男女の中間帯域（145〜175 Hz）に声の中心を合わせてみましょう。", "155〜165 Hz付近でハミングし、ライブグラフの中央黄色帯に線が収まるよう発話します。" }
    },
    /* Slot 7: NB VTL Balance */
    {
        { "Equilibrar la resonancia entre pecho y boca", "Combina calidez y claridad colocando la voz en el centro de la boca (~15.3–16.3 cm).", "Tararea suavemente hacia los labios ('Mmm-Ne') sin presionar." },
        { "Équilibrer la résonance au centre de la bouche", "Alliez chaleur et clarté en plaçant la résonance au milieu de la bouche (~15,3–16,3 cm).", "Fredonnez doucement vers l'avant ('Mmm-Né') tout en gardant la gorge ouverte." },
        { "Bilanciare la risonanza tra petto e bocca", "Unisci calore e chiarezza posizionando il suono al centro della bocca (~15.3–16.3 cm).", "Canticchia piano verso le labbra ('Mmm-Ne') senza forzare la gola." },
        { "Equilibrar a ressonância no centro da boca", "Misture calor e clareza posicionando o som no meio da boca (~15,3–16,3 cm).", "Faça um zumbido leve nos lábios ('Mmm-Né') mantendo a garganta relaxada." },
        { "Breng keel- en mondresonantie in balans", "Combineer warmte en helderheid door de stem in het midden van de mond te plaatsen.", "Neurie zachtjes ('Mmm-Nee') met ontspannen kaak en keel." },
        { "Zrównoważ rezonans między gardłem a ustami", "Połącz ciepło i jasność, kierując dźwięk na środek jamy ustnej (~15,3–16,3 cm).", "Zanuć łagodnie ('Mmm-Ne') ze swobodną szczęką." },
        { "Сбалансируйте резонанс между грудью и ртом", "Соедините теплоту и ясность, удерживая фокус звука в центре полости рта (~15.3–16.3 см).", "Спокойно пропойте «Ммм-Не», не уходя в слишком глубокий бас или резкий верх." },
        { "喉と口腔の共鳴を中立バランスに保つ", "胸声の温かさと口腔の明るさをほどよく混ぜた中間共鳴（約15.3〜16.3 cm）を意識しましょう。", "喉を締めず口元に軽く響かせるように「んー・ね」と発声練習します。" }
    },
    /* Slot 8: NB Vowel Balance */
    {
        { "Centrar la articulación de las vocales", "Mantén labios neutros y una postura central de la lengua para lograr vocales andróginas equilibradas.", "Lee despacio 'E — O — A' sin exagerar la sonrisa ni redondear demasiado los labios." },
        { "Centrer l'articulation des voyelles", "Gardez des lèvres neutres et une langue au centre pour des voyelles naturellement androgynes.", "Enchaînez calmement 'É — O — A' sans étirer ni arrondir exagérément les lèvres." },
        { "Centrare l'articolazione delle vocali", "Mantieni labbra neutre e lingua in posizione centrale per timbri vocalici equilibrati e neutri.", "Pronuncia lentamente 'E — O — A' con viso rilassato e naturale." },
        { "Centralizar a articulação das vogais", "Mantenha lábios neutros e língua em posição média para evitar extremos escuros ou muito brilhantes.", "Leia com calma 'Ê — Ô — Á' mantendo os lábios soltos." },
        { "Klinkers neutraal in het midden plaatsen", "Spreek met ontspannen lippen en een centrale tongpositie voor evenwichtige, neutrale klinkers.", "Zeg rustig 'Ee — Oo — Aa' zonder de lippen te spreiden of te tuiten." },
        { "Wyśrodkuj artykulację samogłosek", "Utrzymuj neutralne wargi i środkowe położenie języka dla zrównoważonej barwy samogłosek.", "Powtarzaj spokojnie 'E — O — A' przy swobodnych ustach." },
        { "Сбалансируйте артикуляцию гласных", "Держите губы в нейтральном положении и язык в центре рта, избегая крайностей по яркости.", "Спокойно проговорите «Э — О — А» без широкой улыбки и сильного округления губ." },
        { "母音の位置を中立のバランスに保つ", "唇を横に引きすぎず丸めすぎない自然な形に保ち、舌を中央付近に置いてバランスの良い母音にしましょう。", "力を抜いて「エー・オー・アー」とゆっくり読み上げて感覚を掴みます。" }
    },
    /* Slot 9: Strength Pitch (all identities) */
    {
        { "Tu tono base ya está en el rango objetivo", "Tu frecuencia base coincide bien con tu objetivo; mantén esta comodidad sin forzar.", "Conserva esta misma altura natural durante conversaciones largas." },
        { "Votre hauteur est déjà dans la cible", "Votre hauteur fondamentale correspond déjà à votre objectif ; gardez cette aisance.", "Maintenez ce registre naturel sans forcer lors des phrases plus longues." },
        { "Il tuo tono base è già in target", "La tua frequenza media rientra già pienamente nella fascia desiderata.", "Mantieni questa altezza naturale e rilassata nelle frasi lunghe." },
        { "Seu tom base já está no alvo", "Sua altura média já está alinhada com o objetivo selecionado.", "Mantenha essa altura confortável e natural ao conversar." },
        { "Je grondtoon zit al precies goed", "Je gemiddelde toonhoogte past al mooi bij jouw gekozen doel.", "Houd deze ontspannen toonhoogte vast zonder spanning." },
        { "Twój ton podstawowy jest już w celu", "Twoja średnia wysokość głosu już dobrze pasuje do wybranego profilu.", "Utrzymuj tę swobodną wysokość głosu podczas dłuższych wypowiedzi." },
        { "Основной тон уже в целевом диапазоне", "Ваша средняя высота голоса уже отлично соответствует выбранной цели.", "Сохраняйте эту естественную высоту без лишнего напряжения." },
        { "基本ピッチはすでに目標範囲内です", "現在の平均ピッチは選択した目標レンジにしっかり収まっています。", "このまま力みのない自然な音高を保って発話してください。" }
    },
    /* Slot 10: Strength VTL */
    {
        { "Resonancia del tracto vocal en objetivo", "Tu longitud aparente y formantes ya coinciden bien con tu perfil vocal.", "Mantén esta postura relajada de garganta y mandíbula." },
        { "Résonance vocale déjà adaptée", "Vos formants et la taille apparente de votre conduit vocal correspondent à votre cible.", "Conservez cette posture naturelle de gorge et de mâchoire." },
        { "Risonanza del tratto vocale in target", "I formanti superiori e la risonanza corrispondono già bene al profilo scelto.", "Mantieni questo assetto rilassato di gola e mascella." },
        { "Ressonância vocal já alinhada", "Seus formantes superiores já combinam muito bem com o objetivo escolhido.", "Preserve essa postura relaxada de garganta e mandíbula." },
        { "Resonantie zit al op doel", "Je bovenste formanten passen al goed bij jouw stemprofiel.", "Houd dezelfde ontspannen kaak- en keelhouding vast." },
        { "Rezonans traktu głosowego w normie", "Twoje wyższe formanty dobrze odpowiadają wybranemu kierunkowi głosu.", "Zachowaj obecną, swobodną pozycję gardła i szczęki." },
        { "Резонанс тракта соответствует цели", "Ваши форманты и тембр уже хорошо согласуются с выбранным профилем.", "Сохраняйте свободное положение челюсти и глотки." },
        { "声道共鳴はすでに理想的な状態です", "フォルマント共鳴は選択した目標プロファイルとよく一致しています。", "喉や顎のリラックスした状態を維持してください。" }
    },
    /* Slot 11: Strength Vowel / Glottal / Sibilant */
    {
        { "Rasgo vocal ya equilibrado y fuerte", "Esta medición ya refuerza positivamente el perfil vocal que seleccionaste.", "No se requiere cambio: sigue hablando con naturalidad." },
        { "Caractéristique vocale déjà optimisée", "Cet indicateur soutient déjà efficacement votre objectif vocal.", "Aucun ajustement requis : conservez cette articulation naturelle." },
        { "Caratteristica vocale già in target", "Questo parametro supporta già in modo naturale il tuo obiettivo vocale.", "Nessuna modifica necessaria: mantieni questo equilibrio." },
        { "Característica vocal já alinhada", "Esta métrica já reforça naturalmente o seu perfil vocal.", "Não precisa ajustar: mantenha sua articulação natural." },
        { "Dit stemkenmerk is al sterk", "Deze meting ondersteunt al op een natuurlijke manier jouw gekozen profiel.", "Geen aanpassing nodig: blijf zo natuurlijk spreken." },
        { "Ta cecha głosu jest już w celu", "Ten parametr już naturalnie wspiera wybrany przez Ciebie profil.", "Nie trzeba nic zmieniać — mów nadal swobodnie." },
        { "Этот показатель уже в оптимуме", "Данный акустический параметр уже поддерживает вашу целевую подачу.", "Коррекция не требуется — сохраняйте естественную манеру речи." },
        { "この指標はすでに良好な状態です", "この音響指標は選択した目標プロファイルを十分に満たしています。", "特別な調整は不要です。このまま自然な発話を維持してください。" }
    }
};

static inline const char *vga_coach_str(int slot, int li, int field) {
    if (li < 2 || li >= VGA_NUM_LANGS || slot < 0 || slot >= 12 || field < 0 || field >= 3) return "";
    return VGA_COACH_TR[slot][li - 2][field];
}

/* Additional distinct coaching slots so Glottal, Sibilant, Prosody, Vowel-strength, Glottal-strength,
   Sibilant-strength, and Pitch-Floor never duplicate titles or exercises in li >= 2 languages.
   Slots: 0=F glottal, 1=F sibilant, 2=F prosody, 3=M glottal, 4=M sibilant, 5=M prosody,
          6=NB glottal, 7=NB sibilant, 8=NB prosody, 9=Str vowel, 10=Str glottal, 11=Str sibilant,
          12=F pitch floor-only */
static const char *const VGA_COACH_EXTRA_TR[13][VGA_NUM_LANGS - 2][3] = {
    /* 0: F Glottal */
    {
        { "Suavizar el cierre vocal y reducir el vocal fry", "Permite un flujo de aire ligeramente más suave al iniciar y terminar frases para evitar crepitación.", "Suspira un 'Haaa...' suave sin chasquido en ~210 Hz y conéctalo con palabras cotidianas." },
        { "Adoucir l'attaque vocale et réduire le craquement", "Laissez passer un filet d'air doux au début et à la fin des phrases pour éviter le vocal fry.", "Soupirez un 'Haaa...' léger vers 210 Hz puis enchaînez avec des mots simples." },
        { "Ammorbidire la chiusura glottica e ridurre il vocal fry", "Lascia scorrere un flusso d'aria dolce all'inizio e alla fine delle frasi per evitare crepitii.", "Sospira un leggero 'Haaa...' intorno a 210 Hz e collegalo a parole comuni." },
        { "Suavizar o ataque vocal e reduzir a crepitação", "Deixe um fluxo de ar leve e constante no início e fim das frases para evitar vocal fry.", "Solte um 'Haaa...' suave em ~210 Hz e emende em palavras naturais do dia a dia." },
        { "Stemaanzet verzachten en gekraak verminderen", "Laat iets meer zachte ademstroom toe aan het begin en einde van zinnen tegen vocal fry.", "Zucht zachtjes 'Haaa...' rond 210 Hz zonder klik en spreek vloeiend door." },
        { "Zmiękcz zwarcie fałdów i ogranicz chrypkę (fry)", "Pozwól na delikatniejszy przepływ powietrza na początku i końcu zdań bez trzeszczenia.", "Westchnij lekko 'Haaa...' około 210 Hz i płynnie przejdź do prostych słów." },
        { "Смягчите атаку звука и уменьшите вокал-фрай", "Добавьте чуть более мягкий и ровный выдох в начале и конце фраз без скрипа связок.", "Спокойно выдохните мягкое «Хааа...» на ~210 Гц и перейдите к обычным словам." },
        { "声門の閉じ方を柔らかくしてボーカルフライを抑える", "文頭や文末で息を少し滑らかに流し、声帯のきしみ（ボーカルフライ）を減らしましょう。", "210 Hz付近で力みのない「ハァー…」という溜息からそのまま話し言葉につなげます。" }
    },
    /* 1: F Sibilant */
    {
        { "Afinar los sonidos 'S' cerca de los dientes frontales", "Coloca la punta de la lengua más cerca de los incisivos superiores con labios relajados para una 'S' más brillante.", "Lee el texto de calibración enfocándote en una 'S' ligera y nítida sin redondear los labios." },
        { "Affiner le son 'S' près des incisives supérieures", "Rapprochez la pointe de la langue de l'arrière des dents de devant avec des lèvres détendues.", "Lisez le passage de calibration en direct avec des 'S' légers et précis." },
        { "Rendere più nitida e anteriore la consonante 'S'", "Avvicina leggermente la punta della lingua agli incisivi superiori senza arrotondare le labbra.", "Leggi il testo di calibrazione mantenendo una 'S' leggera e brillante." },
        { "Deixar o som do 'S' mais nítido nos dentes frontais", "Aproxime a ponta da língua da parte interna dos dentes superiores com lábios relaxados.", "Leia o texto de calibração mantendo o 'S' leve, claro e posicionado à frente." },
        { "Maak 'S'-klanken helderder achter de voortanden", "Breng het puntje van de tong iets dichter naar de bovenste voortanden met ontspannen lippen.", "Lees de kalibratietekst in de live-modus met lichte, heldere 'S'-klanken." },
        { "Wyostrz spółgłoskę 'S' z przodu przy zębach", "Zbliż czubek języka do górnych siekaczy przy luźnych wargach, aby zmniejszyć przednią komorę.", "Przeczytaj tekst kalibracyjny na żywo, utrzymując lekkie i jasne brzmienie 'S'." },
        { "Сделайте звук «С» более ярким у передних зубов", "Приблизьте кончик языка чуть ближе к верхним передним зубам, не округляя губы.", "Прочтите калибровочный текст вживую, сохраняя лёгкое и звонкое «С»." },
        { "サ行（S音）を上の前歯の裏近くでシャープに発音する", "唇を丸めずリラックスさせ、舌先を上の前歯の裏に少し近づけて明るい「S」音を作ります。", "ライブモードで校正テキストを読み、軽やかで澄んだサ行を意識しましょう。" }
    },
    /* 2: F Prosody */
    {
        { "Usar curvas melódicas suaves en lugar de golpes de volumen", "Enfatiza palabras clave subiendo y bajando suavemente el tono (2–4 semitonos) en vez de aumentar solo el volumen.", "Lee frases cotidianas deslizando suavemente la melodía hacia arriba en palabras importantes." },
        { "Privilégier les courbes mélodiques plutôt que les à-coups d'intensité", "Soulignez les mots importants par de douces inflexions de hauteur (2–4 demi-tons) plutôt qu'en parlant plus fort.", "Lisez un texte courant avec des variations mélodiques souples et continues." },
        { "Usare inflessioni melodiche dolci al posto di accenti di volume", "Metti in risalto le parole chiave con morbide salite e discese tonali (2–4 semitoni).", "Leggi frasi quotidiane lasciando scorrere la melodia in modo fluido e musicale." },
        { "Usar variações melódicas suaves em vez de picos de volume", "Destaque palavras importantes com subidas e descidas leves de tom (2–4 semitons) em vez de força.", "Leia o texto cotidiano deslizando o tom suavemente nas palavras-chave." },
        { "Gebruik vloeiende toonhoogtebogen in plaats van luidheid", "Benadruk kernwoorden met zachte stijgingen en dalingen (2–4 halve tonen) in plaats van harder spreken.", "Lees alledaagse zinnen met soepele, licht zingende intonatie." },
        { "Użyj płynnych łuków melodycznych zamiast akcentów głośnością", "Podkreślaj ważne słowa łagodnym uniesieniem tonu (2–4 półtony) zamiast nagłego wzmocnienia głosu.", "Czytaj codzienne zdania z miękką, melodyjną zmianą wysokości tonu." },
        { "Используйте плавную мелодику вместо резких ударений", "Выделяйте ключевые слова мягкими переходами высоты (2–4 полутона) вместо повышения громкости.", "Прочтите разговорный текст с плавными интонационными дугами на важных словах." },
        { "強さではなく滑らかな音程の上下（抑揚）で表現する", "強調したい言葉を声量で押すのではなく、2〜4半音ほどの柔らかな音程のカーブで表現しましょう。", "日常会話文を滑らかな波を描くようなイントネーションで読んでみてください。" }
    },
    /* 3: M Glottal */
    {
        { "Activar un cierre glótico más firme y resonante", "Engrana un contacto vocal más completo y sólido en el pecho sin forzar para reducir la voz aireada.", "Pronuncia sílabas claras y relajadas 'Bu — Du — Gu' en tono grave hasta sentir vibración firme." },
        { "Engager une fermeture glottique plus pleine (moins soufflée)", "Optez pour un accolement franc et détendu des cordes vocales pour enrichir le timbre de poitrine.", "Articulez des syllabes graves et posées 'Bou — Dou — Gou' sans fuite d'air." },
        { "Attivare una chiusura vocale più piena e corposa", "Usa un contatto cordale più saldo ma rilassato per ridurre il soffio e dare pienezza di petto.", "Ripeti sillabe comode e sonore 'Bu — Du — Gu' mantenendo un nucleo stabile." },
        { "Engajar fechamento vocal mais firme e cheio no peito", "Use contato glótico mais completo e natural (sem gritar) para reduzir a soprosidade.", "Fale sílabas graves e firmes 'Bu — Du — Gu' sentindo ressonância sólida no peito." },
        { "Krachtigere, vollere stembandsluiting gebruiken", "Maak de stembandsamenkomst iets steviger en voller (zonder knijpen) voor een rijkere borstklank.", "Spreek ontspannen, volle lettergrepen 'Boe — Doe — Goe' laag en zonder ademverlies." },
        { "Wzmocnij zwarcie fałdów dla pełniejszego brzmienia piersiowego", "Zadbaj o pewniejsze, pełniejsze zwarcie strun bez siłowania się, aby ograniczyć przydech.", "Wymawiaj nisko i dźwięcznie sylaby 'Bu — Du — Gu' bez ucieczki powietrza." },
        { "Сделайте смыкание связок более плотным и грудным", "Используйте более собранный и плотный контакт связок (без напряжения), чтобы убрать лишнюю воздушность.", "Спокойно проговаривайте плотные слоги «Бу — Ду — Гу» в комфортном нижнем регистре." },
        { "息漏れを抑え、芯のある胸声の声門閉鎖を使う", "叫ばずに声帯の合わせを少ししっかりさせると、空気っぽさが減り豊かな胸の響きが出ます。", "低く楽な音程で「ブ・ドゥ・グ」と響きのある音節を発声してから会話に入ります。" }
    },
    /* 4: M Sibilant */
    {
        { "Suavizar los sonidos 'S' ligeramente más atrás", "Retrae un milímetro la punta de la lengua hacia el paladar alveolar con labios sueltos para una 'S' menos aguda.", "Lee el pasaje de calibración manteniendo las 'S' suaves y poco estridentes." },
        { "Adoucir légèrement les consonnes 'S' vers l'arrière", "Reculez à peine la pointe de la langue vers le palais avec des lèvres détendues pour assouplir le 'S'.", "Lisez le texte de calibration en gardant des sifflantes douces et discrètes." },
        { "Ammorbidire leggermente le 'S' arretrando la lingua", "Arretra di un soffio la punta della lingua verso il palato anteriore con labbra morbide.", "Leggi il testo di calibrazione mantenendo le 'S' morbide e naturali." },
        { "Suavizar os sons de 'S' levemente mais atrás", "Recue um pouco a ponta da língua com os lábios relaxados para produzir um 'S' mais grave e suave.", "Leia a passagem de calibração com sibilantes calmas e sem chiados." },
        { "Maak 'S'-klanken iets zachter en verder naar achter", "Trek het puntje van de tong een millimeter terug met ontspannen lippen voor een zachtere 'S'.", "Lees de kalibratietekst met kalme, minder scherpe 'S'-klanken." },
        { "Zmiękcz i lekko cofnij artykulację spółgłoski 'S'", "Cofnij minimalnie czubek języka przy rozluźnionych wargach, aby złagodzić ostre sybilanty.", "Czytaj tekst kalibracyjny z naturalnymi, miękkimi i łagodnymi głoskami 'S'." },
        { "Смягчите звук «С», сместив язык чуть назад", "Отодвиньте кончик языка буквально на миллиметр глубже при расслабленных губах для мягкого «С».", "Прочитайте калибровочный текст спокойно, избегая резкого высокочастотного свиста." },
        { "サ行（S音）をわずかに後ろで柔らかく発音する", "舌先をほんの少し後ろへ引き、唇をリラックスさせることで、鋭さを抑えた落ち着いた「S」になります。", "校正テキストを、力を抜いた柔らかなサ行を意識して読んでみてください。" }
    },
    /* 5: M Prosody */
    {
        { "Mantener línea tonal estable y finales descendentes", "Enfatiza con claridad y duración en lugar de subir demasiado el tono, cerrando frases hacia abajo.", "Lee el texto clásico con ritmo calmo, tono uniforme y cierres descendentes decididos." },
        { "Garder une ligne stable et des fins descendantes", "Appuyez les mots par la clarté et la durée plutôt que par des montées aiguës, et concluez vers le bas.", "Lisez le récit d'un ton posé avec des finales fermes et descendantes." },
        { "Mantenere una base stabile e finali discendenti", "Dai enfasi tramite chiarezza e durata invece che con picchi acuti, chiudendo le frasi verso il basso.", "Leggi il racconto classico con passo calmo e finali chiaramente discendenti." },
        { "Manter base tonal estável e finais descendentes firmes", "Destaque palavras com clareza e firmeza em vez de saltos agudos, encerrando frases para baixo.", "Leia o texto clássico em ritmo calmo com terminações firmes e graves." },
        { "Houd een stabiele toonlijn met dalende zinseinden", "Benadruk woorden via articulatie en duur in plaats van hoge uitschieters en sluit zinnen laag af.", "Lees het verhaal rustig en gelijkmatig met duidelijke dalende slottonen." },
        { "Zachowaj stabilną linię tonu i opadające końce zdań", "Akcentuj wyraźniejszą artykulacją zamiast wysokich skoków i spokojnie opuszczaj głos na końcu.", "Czytaj tekst klasyczny równym, spokojnym tempem z pewnym zejściem w dół na kropkach." },
        { "Сохраняйте ровную высоту и нисходящие окончания", "Выделяйте слова чёткостью, а не скачками вверх, и уверенно опускайте тон к точке.", "Читайте классический текст ровно и спокойно с чётким понижением в конце фраз." },
        { "落ち着いた音程ラインと下がり調子の文末を意識する", "高い音へ跳ね上げるのではなく、はっきりとした長さと明瞭さで強調し、文末はスッと下げましょう。", "『北風と太陽』を一定の落ち着いたトーンで、句点ごとに音を下ろして朗読します。" }
    },
    /* 6: NB Glottal */
    {
        { "Equilibrar el peso vocal y mantener aire constante", "Busca el punto medio entre la fuerza de pecho y la suavidad aireada para un timbre limpio y sin fry.", "Di despacio 'Mmm — Ma — Me' con flujo parejo y finales sin crepitación." },
        { "Équilibrer l'accolement glottique et le souffle", "Trouvez le juste milieu entre fermeté thoracique et douceur soufflée avec un débit d'air régulier.", "Enchaînez doucement 'Mmm — Ma — Mé' sans craquement en fin de phrase." },
        { "Bilanciare il peso vocale con flusso d'aria uniforme", "Resta a metà strada tra chiusura decisa di petto e soffio leggero per un suono nitido.", "Pronuncia 'Mmm — Ma — Me' in modo fluido senza vocal fry a fine frase." },
        { "Equilibrar o peso glótico e manter fluxo de ar firme", "Busque o equilíbrio entre voz cheia de peito e leveza arejada sem crepitações.", "Fale suavemente 'Mmm — Má — Mê' com apoio contínuo até o fim das frases." },
        { "Stemgewicht en constante ademstroom balanceren", "Zoek het midden tussen stevige borstklank en luchtige zachtheid voor een egaal geluid.", "Spreek rustig 'Mmm — Maa — Mee' zonder gekraak aan het eind van de zin." },
        { "Zrównoważ zwarcie fałdów i płynny oddech", "Utrzymaj złoty środek między mocnym brzmieniem piersiowym a lekkim przydechem bez chrypki.", "Wymawiaj płynnie 'Mmm — Ma — Me' z równym podparciem oddechu." },
        { "Сбалансируйте вес голоса и ровный выдох", "Найдите золотую середину между плотным грудным звучанием и мягкой воздушностью без скрипа.", "Спокойно проговорите «Ммм — Ма — Ме» на ровном выдохе до конца фразы." },
        { "声の重さと息の流れを中立バランスに保つ", "強い胸声の圧と息混じりの柔らかさの中間を目指し、息切れや軋みのない安定した発声を意識します。", "「んー・ま・め」を一定の呼吸で滑らかに、語尾が軋まないよう発声しましょう。" }
    },
    /* 7: NB Sibilant */
    {
        { "Centrar la nitidez de la 'S' en rango neutro (6–7 kHz)", "Articula la 'S' cómodamente detrás de los alvéolos superiores con labios relajados para lograr equilibrio.", "Lee frases cotidianas manteniendo las 'S' naturales, claras y centradas." },
        { "Centrer la brillance du 'S' en zone neutre (6–7 kHz)", "Placez le 'S' naturellement derrière l'arcade alvéolaire avec des lèvres détendues sans exagération.", "Lisez des phrases usuelles en direct avec des 'S' nets mais équilibrés." },
        { "Centrare la brillantezza della 'S' nella fascia neutra (6–7 kHz)", "Articola la 'S' dietro gli alveoli superiori con labbra rilassate per un suono chiaro e neutro.", "Leggi il testo di calibrazione mantenendo sibilanti morbide ma nitide." },
        { "Centralizar a nitidez do 'S' na faixa neutra (6–7 kHz)", "Articule o 'S' de forma confortável e relaxada para evitar excesso de brilho ou opacidade.", "Leia o texto de calibração com 'S' natural, limpo e bem equilibrado." },
        { "Centreer 'S'-scherpte rond de neutrale zone (6–7 kHz)", "Vorm de 'S' ontspannen achter de tandkas met losse lippen voor een helder maar neutraal geluid.", "Lees spreekzinnen in de live-modus met ongedwongen, gebalanceerde 'S'-klanken." },
        { "Wyśrodkuj ostrość spółgłoski 'S' w strefie neutralnej (6–7 kHz)", "Artykuluj 'S' swobodnie za górnymi dziąsłami przy rozluźnionych wargach dla naturalnego efektu.", "Przeczytaj tekst z zachowaniem lekkiej, czystej i wyśrodkowanej głoski 'S'." },
        { "Удерживайте чёткость «С» в нейтральной зоне (6–7 кГц)", "Произносите «С» свободно у верхних альвеол при расслабленных губах для сбалансированной чёткости.", "Прочтите калибровочный текст естественно, избегая как слишком резкого свиста, так и глухости." },
        { "サ行（S音）の鋭さを中立帯域（6〜7 kHz）に整える", "唇に力を入れず上の歯茎の後ろあたりで自然に「S」を発音し、明瞭さと落ち着きを両立させます。", "日常の会話文や校正テキストを、自然でバランスの取れたサ行で読みましょう。" }
    },
    /* 8: NB Prosody */
    {
        { "Melodía expresiva equilibrada (±1.8–2.8 semitonos)", "Combina énfasis melódico moderado con cierres tranquilos dentro de la banda neutra de 145–175 Hz.", "Lee 'El viento norte y el sol' con fluidez natural sin saltos bruscos ni monotonía." },
        { "Mélodie expressive équilibrée (±1,8–2,8 demi-tons)", "Associez de légères variations mélodiques à des fins de phrase posées dans la zone 145–175 Hz.", "Lisez 'La bise et le soleil' d'un ton fluide, ni trop monotone ni trop contrasté." },
        { "Melodia espressiva equilibrata (±1,8–2,8 semitoni)", "Abbina un'enfasi melodica moderata a finali calmi restando nella fascia media 145–175 Hz.", "Leggi 'La tramontana e il sole' in modo fluido evitando sia monotonia sia picchi ampi." },
        { "Melodia expressiva equilibrada (±1,8–2,8 semitons)", "Una variações melódicas moderadas com terminações calmas dentro da faixa de 145–175 Hz.", "Leia 'O vento norte e o sol' naturalmente, sem quedas bruscas ou tom robótico." },
        { "Evenwichtige spreekmelodie (±1,8–2,8 halve tonen)", "Combineer lichte intonatiebogen met kalme zinseinden binnen het middengebied van 145–175 Hz.", "Lees 'De noordenwind en de zon' vloeiend zonder extremen omhoog of omlaag." },
        { "Zrównoważona melodia wypowiedzi (±1,8–2,8 półtonu)", "Łącz umiarkowane łuki intonacyjne ze spokojnymi końcami fraz w paśmie 145–175 Hz.", "Przeczytaj tekst płynnie, unikając zarówno monotonii, jak i gwałtownych skoków." },
        { "Уравновешенная интонация (±1.8–2.8 полутона)", "Сочетайте мягкую выразительность со спокойными концами фраз в полосе 145–175 Гц.", "Прочтите текст «Северный ветер и солнце» естественно и ровно без крайностей." },
        { "バランスの取れた表現豊かな抑揚（±1.8〜2.8半音）", "145〜175 Hzの中立帯域の中で、単調にならず大げさすぎない自然な抑揚と穏やかな語尾を組み合わせます。", "『北風と太陽』を適度なイントネーション変化で滑らかに読んでみてください。" }
    },
    /* 9: Strength Vowel (all identities) */
    {
        { "Claridad vocálica ya alineada con tu objetivo", "Tus formantes vocálicos (F1/F2) ya refuerzan naturalmente el perfil vocal elegido.", "Mantén esta misma postura cómoda y nítida de lengua y labios." },
        { "Clarté des voyelles déjà dans la cible", "Vos résonances vocaliques (F1/F2) soutiennent déjà naturellement votre profil vocal.", "Aucun changement requis : conservez cette articulation précise." },
        { "Chiarezza vocalica già in target", "I formanti delle tue vocali (F1/F2) supportano già naturalmente il profilo selezionato.", "Mantieni questa articolazione pulita e naturale." },
        { "Clareza das vogais já alinhada ao alvo", "Suas ressonâncias vocálicas (F1/F2) já combinam muito bem com seu objetivo.", "Continue falando com essa postura relaxada e clara de lábios e língua." },
        { "Klinkerhelderheid zit al precies goed", "Je klinkerformanten (F1/F2) ondersteunen jouw gekozen stemprofiel al uitstekend.", "Geen aanpassing nodig: blijf zo natuurlijk articuleren." },
        { "Barwa samogłosek już pasuje do celu", "Twoje formanty samogłosek (F1/F2) już naturalnie wspierają wybrany profil.", "Zachowaj obecną, swobodną i wyraźną artykulację." },
        { "Артикуляция гласных уже в целевой зоне", "Ваши форманты гласных (F1/F2) уже естественно соответствуют выбранному профилю.", "Ничего менять не нужно — сохраняйте естественную дикцию." },
        { "母音の明瞭度・調音はすでに目標範囲内です", "母音フォルマント（F1/F2）は選択した目標プロファイルと自然に合致しています。", "現在のリラックスした明瞭な舌と唇の動きをそのまま維持してください。" }
    },
    /* 10: Strength Glottal (all identities) */
    {
        { "Cierre vocal y fluidez de aire óptimos", "Tu contacto glótico (H1–H2) y suavidad sin fry ya están en el rango ideal para tu meta.", "Conserva esta misma respiración cómoda y sin tensión en la garganta." },
        { "Fermeture glottique déjà équilibrée", "Votre accolement vocal (H1–H2) et votre débit d'air correspondent déjà à votre objectif.", "Poursuivez avec cette émission fluide et sans effort." },
        { "Chiusura glottica già ottimale", "Il contatto cordale (H1–H2) e la fluidità del respiro rientrano già perfettamente nel target.", "Mantieni questo flusso d'aria costante e naturale." },
        { "Emissão e fechamento vocal já em ótimo equilíbrio", "Seu equilíbrio glótico (H1–H2) já sustenta naturalmente o perfil escolhido.", "Mantenha essa respiração tranquila e sem esforço na garganta." },
        { "Stembandsluiting en ademsteun al optimaal", "Je stembandcontact (H1–H2) en klankzachtheid sluiten al mooi aan op jouw doel.", "Blijf spreken met deze moeiteloze, regelmatige ademhaling." },
        { "Zwarcie fałdów głosowych już w normie", "Twój parametr zamknięcia głośni (H1–H2) oraz płynność oddechu już wspierają Twój cel.", "Utrzymuj spokojny oddech bez napinania krtani." },
        { "Смыкание связок уже в оптимальном состоянии", "Баланс смыкания связок (H1–H2) и ровность звучания полностью соответствуют цели.", "Продолжайте говорить с таким же лёгким и свободным дыханием." },
        { "声門閉鎖と発声の柔らかさはすでに良好です", "声門閉鎖指標（H1–H2）と息のバランスは目標プロファイルによく合っています。", "このまま喉に力を入れず、安定した呼吸で自然に発話してください。" }
    },
    /* 11: Strength Sibilant (all identities) */
    {
        { "Brillantez de la 'S' ya en tu rango objetivo", "La nitidez de tus consonantes sibilantes ya refuerza naturalmente tu perfil vocal.", "No hace falta ajuste: mantén esta articulación clara y espontánea." },
        { "Netteté des 'S' déjà conforme à votre cible", "La fréquence de vos sifflantes soutient déjà naturellement l'équilibre recherché.", "Aucun ajustement requis : gardez cette prononciation naturelle." },
        { "Articolazione della 'S' già in target", "La nitidezza delle sibilanti supporta già naturalmente il profilo vocale scelto.", "Non serve alcuna modifica: conserva questa chiarezza spontanea." },
        { "Nitidez do 'S' já alinhada com seu objetivo", "As suas consoantes sibilantes já reforçam naturalmente o perfil selecionado.", "Nenhum ajuste necessário: continue articulando naturalmente." },
        { "'S'-klank en helderheid al op doel", "De frequentie van je 'S'-klanken past al goed bij het gekozen stemprofiel.", "Geen wijziging nodig: houd deze natuurlijke articulatie vast." },
        { "Brzmienie spółgłoski 'S' jest już w celu", "Ostrość głosek syczących już naturalnie wspiera wybrany profil głosu.", "Brak potrzeby zmian — zachowaj naturalną artykulację." },
        { "Звучание сибилянтов «С» уже в оптимуме", "Частота ваших свистящих согласных уже гармонирует с целевой подачей.", "Коррекция не нужна — сохраняйте естественную чёткость речи." },
        { "サ行（歯擦音）の響きはすでに理想的です", "子音「S」の周波数バランスは選択した声質プロファイルを十分に満たしています。", "調整は不要です。自然な発音バランスをそのまま維持してください。" }
    },
    /* 12: F Pitch Floor-Only */
    {
        { "Estabilizar los finales de frase por encima de E3", "Tu tono medio ya es óptimo, pero algunas sílabas finales bajan demasiado; sostén la melodía hasta el final.", "Termina frases cotidianas manteniendo la última palabra suavemente apoyada cerca de G3–A3." },
        { "Stabiliser les fins de phrase au-dessus de Mi3", "Votre hauteur moyenne est déjà bonne, mais certaines fins de phrase chutent trop bas ; gardez un léger soutien jusqu'au bout.", "Terminez vos phrases sans laisser tomber l'énergie sur la dernière syllabe." },
        { "Stabilizzare i finali di frase sopra Mi3", "Il tuo tono medio è già in target, ma alcuni finali scendono troppo in basso: sostieni le ultime sillabe.", "Concludi frasi quotidiane tenendo l'ultima parola leggera e sostenuta." },
        { "Estabilizar o final das frases acima de Mi3", "Seu tom médio já está ótimo, mas algumas frases caem muito no final; mantenha o apoio até a última sílaba.", "Fale frases curtas mantendo a palavra final leve e sustentada perto de Sol3–Lá3." },
        { "Zinseinden stabiel boven E3 houden", "Je gemiddelde toonhoogte is al goed, maar zinseinden zakken soms te laag weg; houd lichte steun vast tot het laatste woord.", "Sluit zinnen af met een ontspannen, niet te diepe eindnoot rond G3–A3." },
        { "Ustabilizuj końcówki zdań powyżej E3", "Średnia wysokość głosu jest już właściwa, ale końce fraz opadają zbyt nisko; utrzymaj podparcie do końca słowa.", "Kończ codzienne zdania lekko i miękko bez gwałtownego spadku na ostatniej sylabie." },
        { "Удерживайте окончания фраз выше Ми3 (~165 Гц)", "Ваш средний тон уже в норме, но концы некоторых фраз уходят слишком низко — поддерживайте лёгкость до конца.", "Заканчивайте фразы ровно, удерживая последнее слово около Соль3–Ля3 без провала." },
        { "平均ピッチは良好・文末が下がりすぎないよう支える", "平均の高さは目標内ですが、文末だけ165 Hz（E3）以下に下がりやすいため語尾まで軽く支えましょう。", "日常会話の文末を落とさず、最後の単語までG3〜A3付近にふんわり乗せて練習します。" }
    }
};

static inline const char *vga_coach_extra_str(int slot, int li, int field) {
    if (li < 2 || li >= VGA_NUM_LANGS || slot < 0 || slot >= 13 || field < 0 || field >= 3) return "";
    return VGA_COACH_EXTRA_TR[slot][li - 2][field];
}

/* Opposite-direction NB drills & Female high-pitch strain guard for li >= 2:
   0 = NB pitch lower, 1 = NB VTL warm, 2 = NB vowel relax, 3 = NB glottal cleaner closure, 4 = F pitch strain */
static const char *const VGA_NB_DIR_TR[5][VGA_NUM_LANGS - 2][3] = {
    /* 0: NB Pitch Lower (>175 Hz) */
    {
        { "Bajar el tono medio a la zona neutra (145–175 Hz)", "Deja descansar el tono al exhalar suavemente hacia 145–175 Hz sin tensar la garganta.", "Suspira un 'Ahh' suave hasta ~155–165 Hz y mantén esa zona al leer." },
        { "Abaisser légèrement la hauteur vers la zone neutre (145–175 Hz)", "Laissez votre voix descendre doucement sur l'expiration vers 145–175 Hz sans forcer.", "Soupirez doucement 'Ahh' vers 155–165 Hz et restez dans la bande centrale." },
        { "Abbassare dolcemente il tono nella fascia neutra (145–175 Hz)", "Lascia scendere il tono espirando verso 145–175 Hz in modo naturale e rilassato.", "Sospira piano 'Ahh' verso 155–165 Hz mantenendo la curva nella fascia neutra." },
        { "Baixar suavemente o tom para a zona neutra (145–175 Hz)", "Deixe a voz assentar com calma ao expirar na faixa de 145–175 Hz sem esforço.", "Solte um 'Ahh' suave até ~155–165 Hz e siga falando nessa região." },
        { "Toonhoogte zachtjes laten zakken naar de neutrale zone (145–175 Hz)", "Laat je stem tijdens het uitademen ontspannen zakken naar 145–175 Hz.", "Zucht rustig 'Ahh' naar ~155–165 Hz en spreek verder binnen de middenband." },
        { "Łagodnie obniż ton do strefy neutralnej (145–175 Hz)", "Pozwól głosowi spokojnie opaść na wydechu do pasma 145–175 Hz bez napięcia.", "Westchnij cicho 'Ahh' do ~155–165 Hz i utrzymuj wykres w środkowym paśmie." },
        { "Мягко снизьте тон к нейтральной зоне (145–175 Гц)", "На спокойном выдохе позвольте голосу опуститься в диапазон 145–175 Гц без зажима.", "Тихо вздохните «Ахх» к ~155–165 Гц и удерживайте речь в жёлтой зоне." },
        { "ピッチを少し下げて中立域（145〜175 Hz）へ落ち着かせる", "息を吐きながら力を抜いて145〜175 Hz付近の中間帯域へトーンを下ろしましょう。", "「あー」と息を吐きながら155〜165 Hzへ落とし、黄色い帯域で話します。" }
    },
    /* 1: NB VTL Warm (add subtle throat warmth when <15.3 cm) */
    {
        { "Suavizar la garganta para una resonancia más cálida", "Relaja ligeramente la elevación laríngea y da un poco de espacio atrás para un timbre neutro y cálido.", "Relaja la mandíbula y pronuncia con calma 'Oh — hola a todos' con garganta abierta." },
        { "Ajouter de la chaleur pour équilibrer une résonance très claire", "Détendez le larynx et ouvrez légèrement l'arrière-gorge pour revenir vers un équilibre neutre.", "Relâchez la mâchoire et dites calmement 'Oh — bonjour' avec une gorge souple." },
        { "Aggiungere calore alla gola per bilanciare la brillantezza", "Rilassa leggermente la laringe lasciando un po' di spazio posteriore per un timbro neutro.", "Rilassa la mascella e di' con calma 'Oh — ciao a tutti' con gola morbida." },
        { "Adicionar calor na garganta para equilibrar o brilho", "Relaxe levemente a elevação da laringe abrindo um pouco o fundo da boca para neutralizar o timbre.", "Solte o maxilar e diga calmamente 'Oh — olá pessoal' com a garganta aberta." },
        { "Voeg warmte toe om zeer heldere resonantie te balanceren", "Ontspan het strottenhoofd en geef iets meer ruimte achter in de keel voor een neutraal geluid.", "Laat je kaak los en zeg rustig 'Oh — hallo allemaal' zonder spanning." },
        { "Dodaj ciepła w gardle, by zrównoważyć jasny rezonans", "Rozluźnij krtań i daj nieco przestrzeni z tyłu gardła, by złagodzić bardzo jasne brzmienie.", "Rozluźnij szczękę i powiedz spokojnie 'Oh — cześć wszystkim'." },
        { "Добавьте немного теплоты для нейтрального баланса", "Слегка расслабьте положение гортани и откройте пространство в глубине горла для мягкости.", "Отпустите челюсть и спокойно скажите «О — привет всем» свободным голосом." },
        { "明るすぎる共鳴を和らげ、程よい温かみを加える", "喉の引き上げを少し緩めて奥行きをわずかに広げると、落ち着いた中性的な響きになります。", "顎の力を抜いて、開いた喉で「オー・こんにちは」とゆったり話します。" }
    },
    /* 2: NB Vowel Relax (when overly bright/spread) */
    {
        { "Relajar vocales demasiado brillantes hacia el centro", "Suelta las comisuras de los labios y mantén la lengua neutra para vocales más equilibradas.", "Lee despacio 'E — O — A' con el rostro relajado y sin sonrisa tensa." },
        { "Détendre les voyelles trop brillantes vers le centre", "Relâchez la commissure des lèvres et gardez une langue centrée pour un timbre équilibré.", "Lisez lentement 'É — O — A' sans étirer les lèvres ni arrondir exagérément." },
        { "Rilassare le vocali troppo brillanti verso il centro", "Distendi gli angoli delle labbra mantenendo una postura neutra della lingua.", "Pronuncia con calma 'E — O — A' con viso rilassato e naturale." },
        { "Suavizar vogais muito brilhantes para o centro neutro", "Relaxe os cantos dos lábios e deixe a língua solta no meio da boca para neutralizar o timbre.", "Leia devagar 'Ê — Ô — Á' sem esticar o sorriso nem arredondar demais." },
        { "Ontspan al te felle klinkers naar het neutrale midden", "Laat de mondhoeken los en houd een ontspannen, centrale tongpositie aan.", "Spreek langzaam 'Ee — Oo — Aa' zonder de lippen breed te trekken." },
        { "Rozluźnij zbyt jasne samogłoski w stronę neutralnego środka", "Rozluźnij kąciki ust i utrzymuj spokojną, środkową pozycję języka.", "Czytaj wolno 'E — O — A' bez szerokiego uśmiechu ani mocnego zaokrąglania warg." },
        { "Смягчите слишком яркие гласные к нейтральному центру", "Расслабьте уголки губ и удерживайте нейтральное положение языка для ровных гласных.", "Спокойно произносите «Э — О — А» без растягивания губ в улыбку." },
        { "明るすぎる母音を緩めて中立バランスへ戻す", "口角の引きを緩め、舌を自然な中央に置いて過度な明るさを落ち着かせましょう。", "口元を楽にして「エー・オー・アー」と穏やかに発音します。" }
    },
    /* 3: NB Glottal Too Airy */
    {
        { "Usar un cierre glótico ligeramente más limpio (menos aire)", "Aplica un contacto cordal suave pero nítido para equilibrar el exceso de aire en el tono neutro.", "Pronuncia 'Mmm — Ma — Me' claro y fluido evitando susurros excesivos." },
        { "Engager une fermeture un peu plus nette (moins de souffle)", "Ajoutez un léger contact cordal sans tension pour donner plus de clarté à votre voix neutre.", "Enchaînez clairement 'Mmm — Ma — Mé' avec un son propre et peu soufflé." },
        { "Usare una chiusura più pulita e meno soffiata", "Aggiungi un contatto cordale morbido ma nitido per ridurre l'eccesso di soffio.", "Ripeti con chiarezza 'Mmm — Ma — Me' mantenendo un suono pulito e centrale." },
        { "Usar um fechamento vocal mais limpo e menos soproso", "Dê um pouco mais de foco ao contato das pregas vocais sem tensão para ganhar clareza.", "Diga 'Mmm — Má — Mê' com timbre limpo e menos fuga de ar." },
        { "Gebruik een iets zuiverdere stembandsluiting (minder lucht)", "Geef de stem iets meer heldere kern zonder spanning om overmatige luchtigheid te balanceren.", "Spreek helder en vloeiend 'Mmm — Maa — Mee' zonder te fluisteren." },
        { "Zastosuj czystsze zwarcie strun (mniej przydechu)", "Dodaj odrobinę wyraźniejszego kontaktu fałdów głosowych bez napięcia dla klarowności.", "Mów czysto 'Mmm — Ma — Me' z równym dźwiękiem bez nadmiaru powietrza." },
        { "Сделайте смыкание чуть более чистым (меньше придыхания)", "Добавьте мягкий, но более чёткий контакт связок для ясности без излишнего воздуха.", "Чётко и мягко проговорите «Ммм — Ма — Ме» ровным, не приглушённым звуком." },
        { "息漏れを少し抑え、芯のある明瞭な声門閉鎖に整える", "息っぽい柔らかさを少し抑え、力みのない明瞭な響きを加えると中性的なバランスが整います。", "囁きすぎないよう意識して「んー・ま・め」をクリアに発声しましょう。" }
    },
    /* 4: Female Pitch Strain Guard (>280 Hz) */
    {
        { "Relajar la altura excesiva hacia una voz cómoda y natural", "Por encima de 280 Hz la voz puede sonar tensa; baja suavemente a ~200–245 Hz sin esfuerzo.", "Exhala suavemente y habla cómodo cerca de A3–C4 (~220 Hz) evitando forzar el falsete." },
        { "Détendre une hauteur trop aiguë vers une voix naturelle", "Au-dessus de 280 Hz le timbre peut sembler tendu ; revenez doucement vers ~200–245 Hz.", "Relâchez sur l'expiration autour de La3–Do4 (~220 Hz) sans forcer le larynx." },
        { "Rilassare l'altezza eccessiva verso un registro naturale", "Sopra 280 Hz la voce può risultare tesa: assestati comodamente su ~200–245 Hz.", "Espira e parla con agio intorno a La3–Do4 (~220 Hz) evitando falsetto teso." },
        { "Relaxar a altura excessiva para uma voz natural e confortável", "Acima de 280 Hz a fala pode parecer forçada; desça suavemente para ~200–245 Hz.", "Expire soltando a voz confortável perto de Lá3–Dó4 (~220 Hz) sem tensão no pescoço." },
        { "Ontspan een zeer hoge toon naar een natuurlijke spreekstem", "Boven 280 Hz kan spreken gespannen klinken; zak ontspannen naar ~200–245 Hz.", "Adem uit en spreek comfortabel rond A3–C4 (~220 Hz) zonder keelspanning." },
        { "Rozluźnij zbyt wysoki ton do naturalnego, wygodnego zakresu", "Powyżej 280 Hz głos może brzmieć spięcie; zejdź spokojnie w okolice ~200–245 Hz.", "Wydech i swobodna mowa w pobliżu A3–C4 (~220 Hz) bez napięcia krtani." },
        { "Снизьте избыточную высоту к естественному диапазону", "Выше 280 Гц голос может звучать напряжённо; опустите речь к комфортным ~200–245 Гц.", "Свободно говорите около Ля3–До4 (~220 Гц) без перенапряжения связок." },
        { "高すぎる音程を緩め、自然で楽な声域へ落ち着かせる", "280 Hzを超えると緊張感や裏声っぽさが出やすいため、楽な〜200–245 Hz帯へ下ろしましょう。", "息を吐きながらA3〜C4（約220 Hz）付近で力まず自然に話してみてください。" }
    }
};

static inline const char *vga_nb_dir_str(int slot, int li, int field) {
    if (li < 2 || li >= VGA_NUM_LANGS || slot < 0 || slot >= 5 || field < 0 || field >= 3) return "";
    return VGA_NB_DIR_TR[slot][li - 2][field];
}

/* Direction-specific coaching refinements for li >= 2:
   0 = Male High Vocal Fry (>18% with firm closure)
   1 = Female Fry-Only (gentle closure already on target, reduce phrase-end fry)
   2 = NB Sibilant Low (<5800 Hz: brighten slightly forward)
   3 = NB Sibilant High (>7400 Hz: soften slightly back)
   4 = NB Prosody Monotone (<1.4 st: add gentle 2-3 st melodic movement)
   5 = NB Prosody Wide (>3.2 st: calm wide pitch swings into smooth 2-3 st arcs) */
static const char *const VGA_COACH_DIR2_TR[6][VGA_NUM_LANGS - 2][3] = {
    /* 0: Male High Vocal Fry */
    {
        { "Sostener la voz grave con aire continuo (reducir vocal fry)", "La resonancia grave suena más rica con apoyo de aire constante en lugar de crepitación tensa al final.", "Tararea cómodo en registro de pecho con cuello suelto y mantén el aire fluido hasta el punto." },
        { "Soutenir le grave par un souffle continu (réduire le fry)", "Une voix grave résonne mieux lorsqu'elle est portée par un flux d'air régulier plutôt qu'un craquement serré.", "Fredonnez calmement en voix de poitrine sans tension et gardez l'air fluide jusqu'en fin de phrase." },
        { "Sostenere la voce grave con il fiato (ridurre il vocal fry)", "Il registro grave suona più pieno quando è sostenuto da un flusso d'aria continuo anziché da crepitii compressi.", "Canticchia comodo di petto con collo rilassato e accompagna il respiro fino a fine frase." },
        { "Sustentar a voz grave com fluxo de ar (reduzir o vocal fry)", "A ressonância grave soa mais encorpada com ar contínuo em vez de crepitação tensa no final das frases.", "Faça um zumbido confortável no peito com pescoço solto e mantenha o ar fluindo até o fim." },
        { "Ondersteun een lage stem met ademstroom (minder vocal fry)", "Een lage resonantie klinkt voller met rustige ademsteun dan met geknepen gekraak aan het zinseinde.", "Neurie ontspannen in je borststem met losse nek en houd een gelijkmatige ademstroom aan." },
        { "Podprzyj niski głos oddechem (ogranicz nadmiar vocal fry)", "Niski rezonans brzmi najpełniej przy równym przepływie powietrza zamiast ściśniętego trzeszczenia na końcu zdań.", "Mrucz swobodnie w rejestrze piersiowym z luźną szyją i prowadź oddech do końca frazy." },
        { "Поддержите низкий голос дыханием (меньше вокал-фрая)", "Глубокий тембр звучит богаче на ровном свободном выдохе, а не за счёт зажатого скрипа связок в конце фраз.", "Спокойно помычите в грудном регистре без зажима шеи и сохраняйте плавный выдох до точки." },
        { "低い声を安定した息で支える（過度なボーカルフライを軽減）", "低い共鳴は喉を締めた軋み（フライ）ではなく、文末までゆったり息を流して支えると豊かに響きます。", "首の力を抜いて楽な胸声でハミングし、句点まで滑らかな呼気を保って話しましょう。" }
    },
    /* 1: Female Fry-Only */
    {
        { "Reducir el vocal fry y sostener los finales de frase", "Tu cierre vocal ya es suave, pero el aire cae en crepitación al cerrar frases; mantén un soplo continuo hasta la última sílaba.", "Suspira un 'Haaa...' ligero en ~210 Hz y enlázalo con frases cortas manteniendo el apoyo final." },
        { "Réduire le craquement (vocal fry) en fin de phrase", "Votre fermeture vocale est déjà douce, mais le souffle retombe parfois en fry en fin de phrase ; gardez un flux continu.", "Soupirez un léger 'Haaa...' vers 210 Hz et prolongez ce souffle régulier jusqu'au dernier mot." },
        { "Ridurre il vocal fry sostenendo la fine delle frasi", "La chiusura vocale è già morbida, ma il fiato cala nel vocal fry a fine frase; mantieni aria costante fino all'ultima sillaba.", "Sospira un leggero 'Haaa...' intorno a 210 Hz e porta quel flusso continuo nelle parole finali." },
        { "Reduzir o vocal fry sustentando o fim das frases", "Seu fechamento vocal já é suave, mas o ar cai em crepitação no final; mantenha fluxo leve e contínuo até a última sílaba.", "Solte um 'Haaa...' suave em ~210 Hz e mantenha esse apoio leve até o fim da frase." },
        { "Verminder vocal fry aan het einde van zinnen", "Je stembandsluiting is al zacht, maar de adem zakt aan het zinseinde soms weg in fry; houd lichte ademsteun vast.", "Zucht een zachte 'Haaa...' rond 210 Hz en draag die rustige adem door tot het laatste woord." },
        { "Ogranicz vocal fry i podtrzymuj końce zdań", "Zwarcie fałdów jest już miękkie, ale pod koniec fraz pojawia się chrypka (fry); utrzymaj lekki wydech do ostatniej sylaby.", "Westchnij delikatnie 'Haaa...' około 210 Hz i zachowaj ten płynny oddech do końca zdania." },
        { "Уменьшите вокал-фрай в окончаниях фраз", "Смыкание связок уже мягкое, но к концу фраз дыхание ослабевает и переходит в скрип; сохраняйте лёгкий выдох до конца.", "Мягко выдохните «Хааа...» около 210 Гц и удерживайте плавный поток воздуха на последних словах." },
        { "文末のボーカルフライを抑えて最後まで息を支える", "普段の声門閉鎖は十分柔らかいですが、文末で息が落ちて軋みやすいため最後の音節まで軽く息を流しましょう。", "210 Hz付近で優しい「ハァー…」の息の流れを作り、文末の単語までそのまま支えます。" }
    },
    /* 2: NB Sibilant Low (<5800 Hz) */
    {
        { "Aclarar suavemente las 'S' graves hacia la zona neutra", "Acerca ligeramente la punta de la lengua a los alvéolos superiores para dar nitidez equilibrada (6,0–7,1 kHz).", "Lee frases cotidianas manteniendo una 'S' clara y centrada sin redondear los labios." },
        { "Éclaircir légèrement les 'S' graves vers la zone neutre", "Rapprochez légèrement la pointe de la langue des alvéoles supérieures pour une 'S' nette et équilibrée (6,0–7,1 kHz).", "Lisez des phrases courantes avec des 'S' clairs et centrés sans arrondir les lèvres." },
        { "Schiarire leggermente le 'S' basse verso la fascia neutra", "Avvicina di poco la punta della lingua agli alveoli superiori per una 'S' nitida ed equilibrata (6,0–7,1 kHz).", "Leggi frasi quotidiane mantenendo una 'S' chiara e centrata senza arrotondare le labbra." },
        { "Clarear suavemente os sons de 'S' graves para a faixa neutra", "Aproxime levemente a ponta da língua dos alvéolos superiores para um 'S' limpo e equilibrado (6,0–7,1 kHz).", "Leia frases do dia a dia mantendo um 'S' claro e centralizado sem arredondar os lábios." },
        { "Verhelder lage 'S'-klanken licht richting de neutrale zone", "Breng het puntje van de tong iets dichter bij de bovenste tandkas voor een heldere, neutrale 'S' (6,0–7,1 kHz).", "Lees alledaagse zinnen met een lichte, gecentreerde 'S' zonder lipronding." },
        { "Lekko rozjaśnij niskie 'S' w stronę pasma neutralnego", "Zbliż odrobinę czubek języka do górnych dziąseł, aby uzyskać czyste, wyważone 'S' (6,0–7,1 kHz).", "Czytaj codzienne zdania z wyraźnym, wyśrodkowanym 'S' bez zaokrąglania warg." },
        { "Слегка осветлите низкие «С» к нейтральному диапазону", "Приблизьте кончик языка чуть ближе к верхним альвеолам для чистой сбалансированной «С» (6,0–7,1 кГц).", "Читайте повседневные фразы с чёткой центральной «С», не округляя губы." },
        { "低めのサ行（S音）を少し前にして中立帯域へ明るく整える", "舌先を上の歯茎にわずかに近づけ、6.0〜7.1 kHzのバランスの取れた明瞭な「S」音を作りましょう。", "唇を丸めずリラックスさせ、日常会話文をすっきりとしたサ行で読みます。" }
    },
    /* 3: NB Sibilant High (>7400 Hz) */
    {
        { "Suavizar ligeramente las 'S' agudas hacia la zona neutra", "Relaja las comisuras de los labios y apoya la lengua cómodamente en los alvéolos para centrar la 'S' (6,0–7,1 kHz).", "Lee el texto de calibración dejando las 'S' suaves, limpias y sin silbido agudo." },
        { "Adoucir légèrement les 'S' très aigus vers la zone neutre", "Relâchez la tension des lèvres et laissez la pointe de la langue reposer sur les alvéoles (6,0–7,1 kHz).", "Lisez le texte de calibration avec des 'S' souples, nets et sans sifflement excessif." },
        { "Ammorbidire leggermente le 'S' molto acute verso il centro", "Rilassa la tensione delle labbra lasciando poggiare la lingua comodamente sugli alveoli (6,0–7,1 kHz).", "Leggi il testo di calibrazione mantenendo le 'S' morbide e prive di sibilo acuto." },
        { "Suavizar levemente os sons de 'S' agudos para a faixa neutra", "Relaxe a tensão labial e deixe a ponta da língua pousar confortável nos alvéolos (6,0–7,1 kHz).", "Leia o texto de calibração com 'S' macio, limpo e sem chiado estridente." },
        { "Verzacht scherpe 'S'-klanken licht naar het neutrale midden", "Ontspan de lipspanning en laat de tongpunt rustig bij de tandkas rusten voor een neutrale 'S' (6,0–7,1 kHz).", "Lees de kalibratietekst met rustige, milde 'S'-klanken zonder scherpe sis." },
        { "Lekko zmiękcz ostre 'S' w stronę strefy neutralnej", "Rozluźnij napięcie warg i oprzyj czubek języka swobodnie za dziąsłami dla neutralnego 'S' (6,0–7,1 kHz).", "Przeczytaj tekst kalibracyjny z miękkim, spokojnym 'S' bez ostrego świstu." },
        { "Слегка смягчите резкие «С» к нейтральной зоне", "Расслабьте губы и свободно располагайте кончик языка у альвеол для спокойной «С» (6,0–7,1 кГц).", "Прочтите калибровочный текст с мягкими, естественными «С» без резкого свиста." },
        { "鋭すぎるサ行（S音）を少し和らげて中立帯域へ整える", "口元の緊張を解き、舌先を上の歯茎にゆったり添えて6.0〜7.1 kHzの落ち着いたサ行に整えましょう。", "校正テキストを、鋭い歯擦音を抑えた自然で柔らかなサ行で読みます。" }
    },
    /* 4: NB Prosody Monotone (<1.4 st) */
    {
        { "Añadir suave movimiento melódico (±1,8–2,8 semitonos)", "Tu línea tonal es algo plana; añade ligeras curvas de 2–3 semitonos en palabras clave dentro de 145–175 Hz.", "Lee 'El viento norte y el sol' elevando suavemente las palabras importantes sin perder calma." },
        { "Ajouter un léger relief mélodique (±1,8–2,8 demi-tons)", "Votre contour est un peu plat ; accompagnez les mots clés de douces inflexions de 2–3 demi-tons autour de 145–175 Hz.", "Lisez 'La bise et le soleil' avec un mouvement souple et vivant sans exagérer." },
        { "Aggiungere un morbido movimento melodico (±1,8–2,8 semitoni)", "Il contorno tonale è piuttosto piatto; inserisci lievi curve di 2–3 semitoni sulle parole chiave tra 145–175 Hz.", "Leggi 'La tramontana e il sole' dando un'inflessione naturale e fluida alle frasi." },
        { "Adicionar leve movimento melódico (±1,8–2,8 semitons)", "Sua linha tonal está um pouco reta; inclua curvas suaves de 2–3 semitons nas palavras-chave entre 145–175 Hz.", "Leia 'O vento norte e o sol' com fluidez natural nas palavras importantes." },
        { "Voeg lichte melodische beweging toe (±1,8–2,8 halve tonen)", "Je spreekmelodie is nu vrij vlak; geef kernwoorden een zachte boog van 2–3 halve tonen binnen 145–175 Hz.", "Lees 'De noordenwind en de zon' levendig en vloeiend met subtiele intonatie." },
        { "Dodaj łagodny ruch melodyczny (±1,8–2,8 półtonu)", "Linia tonu jest dość płaska; wprowadź miękkie łuki o 2–3 półtony na ważnych słowach w paśmie 145–175 Hz.", "Przeczytaj tekst płynnie, lekko ożywiając melodię na akcentowanych wyrazach." },
        { "Добавьте мягкое мелодическое движение (±1.8–2.8 полутона)", "Интонация сейчас звучит довольно ровно; добавьте плавные дуги в 2–3 полутона на важных словах в зоне 145–175 Гц.", "Прочтите «Северный ветер и солнце» живо и текуче с лёгкими смысловыми акцентами." },
        { "単調さを和らげ、穏やかな抑揚を加える（±1.8〜2.8半音）", "音程の変化がやや平坦なため、145〜175 Hz帯の中で大事な言葉に2〜3半音の柔らかな動きを添えましょう。", "『北風と太陽』のキーワードに自然な高低のふくらみをつけて滑らかに読みます。" }
    },
    /* 5: NB Prosody Wide (>3.2 st) */
    {
        { "Suavizar saltos amplios hacia una melodía equilibrada (±1,8–2,8 st)", "Modera los picos muy agudos o caídas profundas manteniendo arcos suaves dentro de la banda neutra de 145–175 Hz.", "Lee 'El viento norte y el sol' con fluidez serena y cierres de frase tranquilos." },
        { "Apaiser les grands écarts vers une mélodie équilibrée (±1,8–2,8 st)", "Tempérez les montées très hautes ou chutes profondes en gardant des courbes douces autour de 145–175 Hz.", "Lisez 'La bise et le soleil' d'un ton posé et continu avec des finales calmes." },
        { "Smussare gli sbalzi ampi in una melodia equilibrata (±1,8–2,8 st)", "Riduci i picchi molto acuti o le discese profonde mantenendo archi morbidi nella fascia 145–175 Hz.", "Leggi 'La tramontana e il sole' con passo calmo e contorni più raccolti." },
        { "Suavizar saltos amplos para uma melodia equilibrada (±1,8–2,8 st)", "Modere subidas muito agudas ou quedas bruscas mantendo curvas calmas na faixa neutra de 145–175 Hz.", "Leia 'O vento norte e o sol' de modo sereno e contínuo com finais estáveis." },
        { "Kalmeer grote uitschieters naar een rustige melodie (±1,8–2,8 st)", "Beperk hoge pieken en diepe dalen tot rustige, gelijkmatige bogen rond de neutrale 145–175 Hz-band.", "Lees 'De noordenwind en de zon' kalm en beheerst met rustige zinseinden." },
        { "Wygładź szerokie skoki tonu do spokojnej melodii (±1,8–2,8 st)", "Ogranicz wysokie szczyty i głębokie spadki, utrzymując łagodne łuki w paśmie 145–175 Hz.", "Przeczytaj tekst spokojnym, wyrównanym tokiem ze stabilnymi końcówkami zdań." },
        { "Сгладьте широкие скачки в спокойную мелодику (±1.8–2.8 пт)", "Умерьте слишком высокие подъёмы и глубокие спады, удерживая плавные дуги около полосы 145–175 Гц.", "Прочтите «Северный ветер и солнце» спокойно и собранно с ровными окончаниями." },
        { "大きすぎる音程の振れ幅を穏やかな抑揚に整える（±1.8〜2.8半音）", "急な高音への跳ね上がりや深い落ち込みを控え、145〜175 Hz付近の穏やかなカーブにまとめましょう。", "『北風と太陽』を落ち着いた一定のペースと穏やかな語尾で読んでみてください。" }
    }
};

static inline const char *vga_coach_dir2_str(int slot, int li, int field) {
    if (li < 2 || li >= VGA_NUM_LANGS || slot < 0 || slot >= 6 || field < 0 || field >= 3) return "";
    return VGA_COACH_DIR2_TR[slot][li - 2][field];
}

/* 10-language Warnings & Diagnostics for JSON & Overview UI */
static const char *const VGA_WARN_TBL[3][VGA_NUM_LANGS] = {
    {
        "Audio clipping detected", "Übersteuerung erkannt", "Saturación de audio detectada",
        "Écrêtage audio détecté", "Clipping audio rilevato", "Saturação de áudio detectada",
        "Audioclipping gedetecteerd", "Wykryto przesterowanie dźwięku", "Обнаружен клиппинг аудио", "音割れ（クリッピング）を検出"
    },
    {
        "Low Signal-to-Noise Ratio", "Hohes Hintergrundgeräusch (niedriges SNR)", "Relación señal/ruido baja",
        "Rapport signal/bruit faible", "Rapporto segnale/rumore basso", "Baixa relação sinal-ruído",
        "Lage signaal-ruisverhouding", "Niski stosunek sygnału do szumu (SNR)", "Низкое соотношение сигнал/шум", "背景ノイズが高い (低SNR)"
    },
    {
        "Bimodal pitch detected (Ashman's D=%.2f): %.0f%% near %.0f Hz and %.0f%% near %.0f Hz.",
        "Zwei Tonhöhen-Gruppen erkannt (D=%.2f): %.0f%% bei %.0f Hz und %.0f%% bei %.0f Hz.",
        "Tono bimodal detectado (D=%.2f): %.0f%% en %.0f Hz y %.0f%% en %.0f Hz.",
        "Hauteur bimodale détectée (D=%.2f) : %.0f%% vers %.0f Hz et %.0f%% vers %.0f Hz.",
        "Tono bimodale rilevato (D=%.2f): %.0f%% a %.0f Hz e %.0f%% a %.0f Hz.",
        "Tom bimodal detectado (D=%.2f): %.0f%% em %.0f Hz e %.0f%% em %.0f Hz.",
        "Bimodale toonhoogte (D=%.2f): %.0f%% rond %.0f Hz en %.0f%% rond %.0f Hz.",
        "Wykryto dwumodalny ton (D=%.2f): %.0f%% ok. %.0f Hz i %.0f%% ok. %.0f Hz.",
        "Обнаружена бимодальность тона (D=%.2f): %.0f%% около %.0f Гц и %.0f%% около %.0f Гц.",
        "2峰性ピッチを検出 (D=%.2f): %.0f%%が%.0f Hz付近、%.0f%%が%.0f Hz付近。"
    }
};

static const char *const VGA_DIAG_TBL[9][VGA_NUM_LANGS] = {
    /* 0: Pitch-Resonance divergence */
    {
        "Pitch-Resonance Divergence: Pitch leans %.0f%% F while Vocal Tract leans %.0f%% F.",
        "Abweichung zwischen Tonhöhe (%.0f%% W) und Stimmtrakt (%.0f%% W).",
        "Divergencia entre tono (%.0f%% F) y tracto vocal (%.0f%% F).",
        "Divergence hauteur (%.0f%% F) / conduit vocal (%.0f%% F).",
        "Divergenza tra tono (%.0f%% F) e tratto vocale (%.0f%% F).",
        "Divergência entre tom (%.0f%% F) e trato vocal (%.0f%% F).",
        "Verschil tussen toonhoogte (%.0f%% V) en kanaal (%.0f%% V).",
        "Rozbieżność między tonem (%.0f%% Ż) a traktem (%.0f%% Ż).",
        "Расхождение тона (%.0f%% Ж) и резонанса тракта (%.0f%% Ж).",
        "ピッチ (%.0f%% 女性) と声道共鳴 (%.0f%% 女性) に差があります。"
    },
    /* 1: F pitch+soft+sib strong, overlap throat */
    {
        "Pitch, softness, and 'S' sharpness point strongly female, while upper throat resonance sits near the overlap zone.",
        "Tonhöhe, Stimmweichheit und S-Laute deuten klar weiblich, während die Halsresonanz im Übergangsbereich liegt.",
        "El tono, la suavidad y las 'S' apuntan claramente a femenino, mientras la resonancia superior está en zona neutra.",
        "Hauteur, douceur et sifflantes orientent vers le féminin, avec une résonance en zone neutre.",
        "Tono, morbidezza e 'S' orientano al femminile, mentre la risonanza è nella zona neutra.",
        "Tom, suavidade e 'S' apontam ao feminino, com a ressonância superior na faixa neutra.",
        "Toonhoogte, zachtheid en 'S' wijzen naar vrouwelijk; keelresonantie ligt in het middengebied.",
        "Ton, miękkość i 'S' wskazują na żeński, podczas gdy rezonans gardła jest w strefie przejściowej.",
        "Тон, мягкость и «С» указывают на женский голос, а резонанс тракта — в переходной зоне.",
        "ピッチ・柔らかさ・サ行が女性寄り、声道共鳴は中間帯域です。"
    },
    /* 2: F pitch+soft strong, overlap throat */
    {
        "Pitch and softness point strongly female, while upper throat resonance sits near the overlap zone.",
        "Tonhöhe und Stimmweichheit deuten klar weiblich, während die Halsresonanz im Übergangsbereich liegt.",
        "El tono y la suavidad apuntan claramente a femenino, mientras la resonancia está en zona neutra.",
        "Hauteur et douceur orientent vers le féminin, avec une résonance en zone neutre.",
        "Tono e morbidezza orientano al femminile, mentre la risonanza è nella zona neutra.",
        "Tom e suavidade apontam ao feminino, com a ressonância superior na faixa neutra.",
        "Toonhoogte en zachtheid wijzen naar vrouwelijk; keelresonantie ligt in het middengebied.",
        "Ton i miękkość wskazują na żeński, a rezonans gardła jest w strefie przejściowej.",
        "Тон и мягкость указывают на женский голос, а резонанс — в переходной зоне.",
        "ピッチと声の柔らかさが女性寄り、声道共鳴は中間帯域です。"
    },
    /* 3: F pitch+sib strong, overlap throat */
    {
        "Pitch and 'S' sharpness point strongly female, while upper throat resonance sits near the overlap zone.",
        "Tonhöhe und S-Laute deuten klar weiblich, während die Halsresonanz im Übergangsbereich liegt.",
        "El tono y las 'S' apuntan claramente a femenino, mientras la resonancia está en zona neutra.",
        "Hauteur et sifflantes orientent vers le féminin, avec une résonance en zone neutre.",
        "Tono e 'S' orientano al femminile, mentre la risonanza è nella zona neutra.",
        "Tom e 'S' apontam ao feminino, com a ressonância superior na faixa neutra.",
        "Toonhoogte en 'S'-scherpte wijzen naar vrouwelijk; keelresonantie ligt in het middengebied.",
        "Ton i ostrość 'S' wskazują na żeński, a rezonans jest w strefie przejściowej.",
        "Тон и чёткость «С» указывают на женский голос, а резонанс — в переходной зоне.",
        "ピッチとサ行が女性寄り、声道共鳴は中間帯域です。"
    },
    /* 4: F pitch strong, overlap throat */
    {
        "Pitch points strongly female, while upper throat resonance sits near the overlap zone.",
        "Die Tonhöhe deutet klar weiblich, während die Halsresonanz im Übergangsbereich liegt.",
        "El tono apunta claramente a femenino, mientras la resonancia está en zona neutra.",
        "La hauteur oriente vers le féminin, avec une résonance en zone neutre.",
        "Il tono orienta al femminile, mentre la risonanza è nella zona neutra.",
        "O tom aponta ao feminino, enquanto a ressonância está na faixa neutra.",
        "De toonhoogte wijst naar vrouwelijk, terwijl de keelresonantie in het middengebied ligt.",
        "Ton wskazuje na żeński, a rezonans gardła mieści się w strefie przejściowej.",
        "Высота тона указывает на женский голос, а резонанс — в переходной зоне.",
        "ピッチが女性寄り、声道共鳴は中間帯域に位置しています。"
    },
    /* 5: High concordance female (+soft vs basic) */
    {
        "High Concordance: Pitch, softness, and vocal tract resonance agree strongly female.",
        "Hohe Übereinstimmung aller Hauptmerkmale für weiblich.",
        "Alta concordancia: el tono, la suavidad y la resonancia coinciden claramente en femenino.",
        "Forte concordance : hauteur, douceur et résonance concordent vers le féminin.",
        "Alta concordanza: tono, morbidezza e risonanza convergono sul femminile.",
        "Alta concordância: tom, suavidade e ressonância apontam juntos para o feminino.",
        "Hoge overeenstemming: toonhoogte, zachtheid en resonantie wijzen samen naar vrouwelijk.",
        "Wysoka zgodność: ton, miękkość i rezonans wspólnie wskazują profil żeński.",
        "Высокая согласованность: тон, мягкость и резонанс сходятся на женском профиле.",
        "高い一致度：ピッチ・柔らかさ・声道共鳴すべてが女性的特徴を示しています。"
    },
    {
        "High Concordance: Pitch and vocal tract resonance agree strongly female.",
        "Tonhöhe und Stimmtrakt-Resonanz stimmen klar weiblich überein.",
        "Alta concordancia: tono y resonancia coinciden claramente en femenino.",
        "Forte concordance : hauteur et résonance concordent clairement vers le féminin.",
        "Alta concordanza: tono e risonanza convergono sul femminile.",
        "Alta concordância: tom e ressonância apontam juntos para o feminino.",
        "Hoge overeenstemming: toonhoogte en resonantie wijzen samen naar vrouwelijk.",
        "Wysoka zgodność: ton i rezonans wspólnie wskazują profil żeński.",
        "Высокая согласованность: тон и резонанс сходятся на женском профиле.",
        "高い一致度：ピッチと声道共鳴の両方が女性的特徴を示しています。"
    },
    /* 7: High concordance male (+soft vs basic) */
    {
        "High Concordance: Pitch, vocal cord closure, and throat resonance agree strongly male.",
        "Hohe Übereinstimmung aller Hauptmerkmale für männlich.",
        "Alta concordancia: el tono, la emisión glótica y la resonancia coinciden claramente en masculino.",
        "Forte concordance : hauteur, fermeture vocale et résonance concordent vers le masculin.",
        "Alta concordanza: tono, chiusura vocale e risonanza convergono sul maschile.",
        "Alta concordância: tom, fechamento glótico e ressonância apontam para o masculino.",
        "Hoge overeenstemming: toonhoogte, stembandsignaal en resonantie wijzen naar mannelijk.",
        "Wysoka zgodność: ton, zwarcie i rezonans wspólnie wskazują profil męski.",
        "Высокая согласованность: тон, смыкание и резонанс сходятся на мужском профиле.",
        "高い一致度：ピッチ・声門閉鎖・声道共鳴すべてが男性的特徴を示しています。"
    },
    /* 8: Octave doubling guard */
    {
        "Octave-doubling guard corrected %d frame(s).",
        "Oktav-Schutz hat %d Abschnitt(e) korrigiert.",
        "La protección de octava corrigió %d tramo(s).",
        "Le filtre d'octave a corrigé %d trame(s).",
        "La protezione d'ottava ha corretto %d frame.",
        "A proteção de oitava corrigiu %d quadro(s).",
        "Octaaf-beveiliging heeft %d frame(s) gecorrigeerd.",
        "Ochrona oktawowa skorygowała %d ramki(ek).",
        "Защита от октавных удвоений исправила %d кадр(ов).",
        "オクターブ倍音ガードにより %d フレームを補正しました。"
    }
};

static const char *const VGA_DIAG_MALE_BASIC[VGA_NUM_LANGS] = {
    "High Concordance: Pitch and vocal tract resonance agree strongly male.",
    "Tonhöhe und Stimmtrakt-Resonanz stimmen klar männlich überein.",
    "Alta concordancia: tono y resonancia coinciden claramente en masculino.",
    "Forte concordance : hauteur et résonance concordent clairement vers le masculin.",
    "Alta concordanza: tono e risonanza convergono sul maschile.",
    "Alta concordância: tom e ressonância apontam juntos para o masculino.",
    "Hoge overeenstemming: toonhoogte en resonantie wijzen samen naar mannelijk.",
    "Wysoka zgodność: ton i rezonans wspólnie wskazują profil męski.",
    "Высокая согласованность: тон и резонанс сходятся на мужском профиле.",
    "高い一致度：ピッチと声道共鳴の両方が男性的特徴を示しています。"
};

static const char *const VGA_MD_LBL[6][VGA_NUM_LANGS] = {
    { "File", "Datei", "Archivo", "Fichier", "File", "Arquivo", "Bestand", "Plik", "Файл", "ファイル" },
    { "Verdict", "Ergebnis", "Resultado", "Verdict", "Risultato", "Resultado", "Oordeel", "Werdykt", "Вердикт", "判定" },
    { "Pillar", "Säule", "Pilar", "Pilier", "Pilastro", "Pilar", "Pijler", "Filar", "Параметр", "指標" },
    { "Status", "Status", "Estado", "Statut", "Stato", "Estado", "Status", "Status", "Статус", "状態" },
    { "Engine", "Rechenkern", "Motor", "Moteur", "Motore", "Motor", "Engine", "Silnik", "Движок", "エンジン" },
    { "Median", "Median", "Mediana", "Médiane", "Mediana", "Mediana", "Mediaan", "Mediana", "Медиана", "中央値" }
};

static const char *const VGA_DIAG_NOISE_REDUCED[VGA_NUM_LANGS] = {
    "Background noise filter applied to reduce steady hum/hiss while preserving speech clarity.",
    "Hintergrundrauschfilter angewandt, um gleichmäßiges Brummen/Rauschen bei erhaltener Sprachklarheit zu reduzieren.",
    "Se aplicó un filtro de ruido de fondo para reducir zumbidos y siseos constantes manteniendo la claridad de la voz.",
    "Filtre de bruit de fond appliqué pour réduire le bourdonnement/souffle continu tout en préservant la clarté vocale.",
    "Filtro antirumore applicato per ridurre ronzii e fruscii costanti preservando la chiarezza della voce.",
    "Filtro de ruído de fundo aplicado para reduzir zumbidos e chiados constantes mantendo a clareza da fala.",
    "Achtergrondruisfilter toegepast om constante brom/ruis te verminderen met behoud van spraakhelderheid.",
    "Zastosowano filtr szumu tła, aby zredukować stałe buczenie i syczenie przy zachowaniu wyrazistości mowy.",
    "Применён фильтр фонового шума для подавления постоянного гула и шипения с сохранением разборчивости речи.",
    "音声の明瞭さを保ちながら定常的なハム音やサーというノイズを抑えるため、背景ノイズフィルターを適用しました。"
};

#endif


