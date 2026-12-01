use std::sync::atomic::{AtomicU8, Ordering};

/// All 13 supported interface languages for Kit Designer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Language {
    En = 0,
    Fr = 1,
    De = 2,
    Es = 3,
    It = 4,
    Pt = 5,
    Ru = 6,
    Ar = 7,
    Tr = 8,
    Ja = 9,
    Ko = 10,
    ZhCn = 11,
    ZhTw = 12,
}

impl Language {
    pub const ALL: &'static [Language] = &[
        Language::En,
        Language::Fr,
        Language::De,
        Language::Es,
        Language::It,
        Language::Pt,
        Language::Ru,
        Language::Ar,
        Language::Tr,
        Language::Ja,
        Language::Ko,
        Language::ZhCn,
        Language::ZhTw,
    ];

    pub const fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Fr => "fr",
            Self::De => "de",
            Self::Es => "es",
            Self::It => "it",
            Self::Pt => "pt",
            Self::Ru => "ru",
            Self::Ar => "ar",
            Self::Tr => "tr",
            Self::Ja => "ja",
            Self::Ko => "ko",
            Self::ZhCn => "zh-CN",
            Self::ZhTw => "zh-TW",
        }
    }

    pub const fn gpui_locale(self) -> &'static str {
        match self {
            Self::Pt => "pt-BR",
            other => other.code(),
        }
    }

    pub const fn native_name(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::Fr => "Français",
            Self::De => "Deutsch",
            Self::Es => "Español",
            Self::It => "Italiano",
            Self::Pt => "Português",
            Self::Ru => "Русский",
            Self::Ar => "العربية",
            Self::Tr => "Türkçe",
            Self::Ja => "日本語",
            Self::Ko => "한국어",
            Self::ZhCn => "简体中文",
            Self::ZhTw => "繁體中文",
        }
    }

    pub fn from_code(raw: &str) -> Self {
        let trimmed = raw.trim();
        for &lang in Self::ALL {
            if lang.code().eq_ignore_ascii_case(trimmed)
                || lang.native_name() == trimmed
                || lang.gpui_locale().eq_ignore_ascii_case(trimmed)
            {
                return lang;
            }
        }
        let normalized = trimmed.to_ascii_lowercase().replace('_', "-");
        match normalized.as_str() {
            "zh-tw" | "zh-hant" | "zh-hant-tw" | "zh-hk" | "zh-mo"
            | "traditional chinese" | "chinese traditional" | "traditional-chinese"
            | "chinese-traditional" | "繁体中文" => Self::ZhTw,
            "zh" | "zh-cn" | "zh-hans" | "zh-hans-cn" | "zh-sg"
            | "simplified chinese" | "chinese simplified" | "simplified-chinese"
            | "chinese-simplified" => Self::ZhCn,
            _ => Self::En,
        }
    }

    pub fn from_u8(val: u8) -> Self {
        Self::ALL.get(val as usize).copied().unwrap_or(Self::En)
    }
}

static CURRENT_LANG: AtomicU8 = AtomicU8::new(Language::En as u8);

pub fn current_language() -> Language {
    Language::from_u8(CURRENT_LANG.load(Ordering::Relaxed))
}

pub fn set_language(lang: Language) {
    CURRENT_LANG.store(lang as u8, Ordering::Relaxed);
    gpui_kit::component::set_locale(lang.gpui_locale());
}

pub fn tr(key: &str) -> &'static str {
    tr_lang(current_language(), key)
}

pub fn tr_lang(lang: Language, key: &str) -> &'static str {
    let idx = lang as usize;
    for (k, table) in TRANSLATIONS {
        if *k == key {
            return table[idx];
        }
    }
    "?"
}

// Column order: [En, Fr, De, Es, It, Pt, Ru, Ar, Tr, Ja, Ko, ZhCn, ZhTw]
const TRANSLATIONS: &[(&str, [&str; 13])] = &[
    ("mode.design", ["Design", "Design", "Entwurf", "Diseño", "Design", "Design", "Дизайн", "تصميم", "Tasarım", "デザイン", "디자인", "设计", "設計"]),
    ("mode.split", ["Split", "Divisé", "Geteilt", "Dividido", "Diviso", "Dividido", "Сплит", "تقسيم", "Bölünmüş", "分割", "분할", "分栏", "分欄"]),
    ("mode.xml", ["XML", "XML", "XML", "XML", "XML", "XML", "XML", "XML", "XML", "XML", "XML", "XML", "XML"]),
    ("mode.preview", ["Preview", "Aperçu", "Vorschau", "Vista previa", "Anteprima", "Prévia", "Просмотр", "معاينة", "Önizleme", "プレビュー", "미리보기", "预览", "預覽"]),
    ("theme.light", ["Light", "Clair", "Hell", "Claro", "Chiaro", "Claro", "Светлая", "فاتح", "Açık", "ライト", "라이트", "浅色", "淺色"]),
    ("theme.dark", ["Dark", "Sombre", "Dunkel", "Oscuro", "Scuro", "Escuro", "Тёмная", "داكن", "Koyu", "ダーク", "다크", "深色", "深色"]),
    ("tb.new", ["New", "Nouveau", "Neu", "Nuevo", "Nuovo", "Novo", "Создать", "جديد", "Yeni", "新規", "새 파일", "新建", "新增"]),
    ("tb.open", ["Open", "Ouvrir", "Öffnen", "Abrir", "Apri", "Abrir", "Открыть", "فتح", "Aç", "開く", "열기", "打开", "開啟"]),
    ("tb.recent_files", ["Recent Files", "Fichiers récents", "Zuletzt verwendet", "Archivos recientes", "File recenti", "Arquivos recentes", "Недавние файлы", "الملفات الأخيرة", "Son Dosyalar", "最近開いたファイル", "최근 파일", "最近打开的文件", "最近開啟的檔案"]),
    ("tb.recent_empty", ["No recent files", "Aucun fichier récent", "Keine letzten Dateien", "Sin archivos recientes", "Nessun file recente", "Sem arquivos recentes", "Нет недавних файлов", "لا توجد ملفات حديثة", "Son dosya yok", "履歴はありません", "최근 파일 없음", "暂无最近文件", "尚無最近檔案"]),
    ("tb.clear_recent", ["Clear Recent Files", "Effacer l'historique", "Verlauf leeren", "Limpiar recientes", "Cancella recenti", "Limpar recentes", "Очистить список", "مسح القائمة", "Geçmişi Temizle", "履歴を消去", "최근 기록 지우기", "清空最近记录", "清除最近紀錄"]),
    ("tb.open_browse", ["Open File…", "Ouvrir un fichier…", "Datei öffnen…", "Abrir archivo…", "Apri file…", "Abrir arquivo…", "Открыть файл…", "فتح ملف…", "Dosya Aç…", "ファイルを開く…", "파일 열기…", "打开文件…", "開啟檔案…"]),
    ("tb.save", ["Save", "Enregistrer", "Speichern", "Guardar", "Salva", "Salvar", "Сохранить", "حفظ", "Kaydet", "保存", "저장", "保存", "儲存"]),
        ("tb.save_as", ["Save As", "Enregistrer sous", "Speichern unter", "Guardar como", "Salva come", "Salvar como", "Сохранить как", "حفظ باسم", "Farklı Kaydet", "別名保存", "다른 이름으로 저장", "另存为", "另存新檔"]),
    ("tb.export_png", ["Export PNG", "Exporter PNG", "Als PNG exportieren", "Exportar PNG", "Esporta PNG", "Exportar PNG", "Экспорт PNG", "تصدير PNG", "PNG Dışa Aktar", "PNG 書き出し", "PNG 내보내기", "导出 PNG", "匯出 PNG"]),
    ("tb.samples", ["Samples", "Exemples", "Beispiele", "Ejemplos", "Esempi", "Exemplos", "Примеры", "أمثلة", "Örnekler", "サンプル", "샘플", "示例", "範例"]),
    ("tb.prefs", ["Prefs", "Préférences", "Einstellungen", "Preferencias", "Preferenze", "Preferências", "Настройки", "التفضيلات", "Tercihler", "設定", "설정", "设置", "設定"]),
    ("tb.about", ["About", "À propos", "Über", "Acerca de", "Info", "Sobre", "О программе", "حول", "Hakkında", "情報", "정보", "关于", "關於"]),
    ("tb.undo", ["Undo", "Annuler", "Rückgängig", "Deshacer", "Annulla", "Desfazer", "Отменить", "تراجع", "Geri Al", "元に戻す", "실행 취소", "撤销", "復原"]),
    ("tb.redo", ["Redo", "Rétablir", "Wiederholen", "Rehacer", "Ripeti", "Refazer", "Повторить", "إعادة", "Yinele", "やり直す", "다시 실행", "重做", "重做"]),
    ("palette.title", ["LIBRARY (gpui-kit 0.11.0)", "BIBLIOTHÈQUE (gpui-kit 0.11.0)", "BIBLIOTHEK (gpui-kit 0.11.0)", "BIBLIOTECA (gpui-kit 0.11.0)", "LIBRERIA (gpui-kit 0.11.0)", "BIBLIOTECA (gpui-kit 0.11.0)", "БИБЛИОТЕКА (gpui-kit 0.11.0)", "المكتبة (gpui-kit 0.11.0)", "KÜTÜPHANE (gpui-kit 0.11.0)", "ライブラリ (gpui-kit 0.11.0)", "라이브러리 (gpui-kit 0.11.0)", "组件库 (gpui-kit 0.11.0)", "元件庫 (gpui-kit 0.11.0)"]),
    ("hierarchy.title", ["DOCUMENT HIERARCHY", "HIÉRARCHIE DU DOCUMENT", "DOKUMENTSTRUKTUR", "JERARQUÍA DEL DOCUMENTO", "GERARCHIA DOCUMENTO", "HIERARQUIA DO DOCUMENTO", "ИЕРАРХИЯ ДОКУМЕНТА", "تسلسل المستند", "BELGE HİYERARŞİSİ", "ドキュメント階層", "문서 계층", "文档结构树", "文件階層樹"]),
    ("xml.title", ["GXML XML SOURCE", "SOURCE XML GXML", "GXML-XML-QUELLE", "CÓDIGO XML GXML", "SORGENTE XML GXML", "CÓDIGO XML GXML", "ИСХОДНИК GXML XML", "مصدر GXML XML", "GXML XML KAYNAĞI", "GXML XML ソース", "GXML XML 소스", "GXML XML 源码", "GXML XML 原始碼"]),
    ("xml.format", ["Format", "Formater", "Formatieren", "Formatear", "Formatta", "Formatar", "Формат", "تنسيق", "Biçimlendir", "整形", "포맷", "格式化", "格式化"]),
    ("insp.empty", ["Select a component on the canvas or hierarchy.", "Sélectionnez un composant sur le canevas ou la hiérarchie.", "Wählen Sie eine Komponente auf der Leinwand oder in der Struktur.", "Seleccione un componente en el lienzo o en la jerarquía.", "Seleziona un componente sulla tela o nella gerarchia.", "Selecione um componente na tela ou hierarquia.", "Выберите компонент на холсте или в иерархии.", "اختر مكوّنًا من اللوحة أو التسلسل الهرمي.", "Tuvalden veya hiyerarşiden bir bileşen seçin.", "キャンバスまたは階層からコンポーネントを選択してください。", "캔버스나 계층에서 컴포넌트를 선택하세요.", "请在画布或文档结构树中选择一个组件。", "請在畫布或階層樹中選擇一個元件。"]),
    ("insp.tab.props", ["Props", "Props", "Props", "Props", "Props", "Props", "Свойства", "الخصائص", "Özellikler", "プロパティ", "속성", "属性", "屬性"]),
    ("insp.tab.layout", ["Layout", "Mise en page", "Layout", "Diseño", "Layout", "Layout", "Макет", "التخطيط", "Düzen", "レイアウト", "레이아웃", "布局", "版面"]),
    ("insp.tab.style", ["Style", "Style", "Stil", "Estilo", "Stile", "Estilo", "Стиль", "النمط", "Stil", "スタイル", "스타일", "样式", "樣式"]),
    ("insp.tab.docs", ["Docs", "Docs", "Doku", "Docs", "Docs", "Docs", "Докум.", "المستندات", "Belgeler", "ドキュメント", "문서", "文档", "文件"]),
    ("insp.dimensions", ["DIMENSIONS", "DIMENSIONS", "ABMESSUNGEN", "DIMENSIONES", "DIMENSIONI", "DIMENSÕES", "РАЗМЕРЫ", "الأبعاد", "BOYUTLAR", "寸法", "크기", "尺寸", "尺寸"]),
    ("insp.spacing", ["SPACING", "ESPACEMENT", "ABSTÄNDE", "ESPACIADO", "SPAZIATURA", "ESPAÇAMENTO", "ОТСТУПЫ", "التباعد", "BOŞLUKLAR", "余白", "간격", "间距", "間距"]),
    ("insp.flexbox", ["FLEXBOX", "FLEXBOX", "FLEXBOX", "FLEXBOX", "FLEXBOX", "FLEXBOX", "FLEXBOX", "FLEXBOX", "FLEXBOX", "FLEXBOX", "FLEXBOX", "弹性布局", "彈性版面"]),
    ("insp.colors", ["COLORS & THEME TOKENS", "COULEURS & JETONS", "FARBEN & THEME-TOKENS", "COLORES Y TOKENS", "COLORI E TOKEN TEMA", "CORES E TOKENS", "ЦВЕТА И ТОКЕНЫ", "الألوان والسمات", "RENKLER VE TEMA", "カラー・テーマトークン", "색상 및 테마 토큰", "颜色与主题令牌", "顏色與主題權杖"]),
    ("insp.width", ["Width", "Largeur", "Breite", "Ancho", "Larghezza", "Largura", "Ширина", "العرض", "Genişlik", "幅", "너비", "宽度", "寬度"]),
    ("insp.height", ["Height", "Hauteur", "Höhe", "Alto", "Altezza", "Altura", "Высота", "الارتفاع", "Yükseklik", "高さ", "높이", "高度", "高度"]),
    ("insp.bg", ["Background", "Arrière-plan", "Hintergrund", "Fondo", "Sfondo", "Fundo", "Фон", "الخلفية", "Arka plan", "背景", "배경", "背景色", "背景色"]),
    ("insp.text_color", ["Text color", "Couleur texte", "Textfarbe", "Color texto", "Colore testo", "Cor do texto", "Цвет текста", "لون النص", "Metin rengi", "文字色", "글자 색", "文字颜色", "文字顏色"]),
    ("insp.border_color", ["Border color", "Couleur bordure", "Rahmenfarbe", "Color borde", "Colore bordo", "Cor da borda", "Цвет рамки", "لون الحدود", "Kenarlık rengi", "枠線色", "테두리 색", "边框颜色", "邊框顏色"]),
    ("insp.copy_attrs", ["Copy Style/Props", "Copier style/props", "Stil/Props kopieren", "Copiar estilo/props", "Copia stile/props", "Copiar estilo/props", "Копировать стиль", "نسخ النمط/الخصائص", "Stil/Özellik Kopyala", "属性・スタイルコピー", "속성/스타일 복사", "复制属性样式", "複製屬性樣式"]),
    ("insp.copy_attrs.tip", ["Copy existing properties, layouts & styles from this component", "Copier les propriétés, mises en page et styles existants", "Vorhandene Eigenschaften, Layouts & Stile kopieren", "Copiar propiedades, diseño y estilos existentes", "Copia proprietà, layout e stili esistenti", "Copiar propriedades, layout e estilos existentes", "Скопировать существующие свойства, макет и стили", "نسخ الخصائص والتخطيط والأنماط الحالية", "Mevcut özellik, düzen ve stilleri kopyala", "現在のプロパティ・レイアウト・スタイルをコピー", "현재 컴포넌트의 속성, 레이아웃 및 스타일 복사", "复制当前组件已有的属性、布局和样式", "複製目前元件已有的屬性、版面與樣式"]),
    ("insp.paste_attrs", ["Paste Matched", "Coller compatibles", "Passende einfügen", "Pegar compatibles", "Incolla compatibili", "Colar compatíveis", "Вставить совпавшие", "لصق المتطابق", "Eşleşenleri Yapıştır", "一致分を貼付", "일치 항목 붙여넣기", "粘贴匹配项", "貼上相符項目"]),
    ("insp.paste_attrs.empty_tip", ["Copy attributes from a component first", "Copiez d'abord les attributs d'un composant", "Zuerst Attribute einer Komponente kopieren", "Primero copie los atributos de un componente", "Copia prima gli attributi di un componente", "Copie os atributos de um componente primeiro", "Сначала скопируйте атрибуты компонента", "انسخ سمات مكوّن أولًا", "Önce bir bileşenden öznitelik kopyalayın", "先に別のコンポーネントからコピーしてください", "먼저 다른 컴포넌트에서 복사하세요", "请先从某个组件复制属性和样式", "請先從其他元件複製屬性與樣式"]),
    ("ctx.duplicate", ["Duplicate", "Dupliquer", "Duplizieren", "Duplicar", "Duplica", "Duplicar", "Дублировать", "تكرار", "Çoğalt", "複製", "복제", "复制组件", "複製元件"]),
    ("ctx.delete", ["Delete", "Supprimer", "Löschen", "Eliminar", "Elimina", "Excluir", "Удалить", "حذف", "Sil", "削除", "삭제", "删除组件", "刪除元件"]),
    ("ctx.wrap_vstack", ["Wrap in VStack", "Envelopper dans VStack", "In VStack einschließen", "Envolver en VStack", "Avvolgi in VStack", "Envolver em VStack", "Обернуть в VStack", "تغليف في VStack", "VStack içine sar", "VStack で囲む", "VStack으로 감싸기", "包裹到 VStack", "包裹到 VStack"]),
    ("ctx.wrap_hstack", ["Wrap in HStack", "Envelopper dans HStack", "In HStack einschließen", "Envolver en HStack", "Avvolgi in HStack", "Envolver em HStack", "Обернуть в HStack", "تغليف في HStack", "HStack içine sar", "HStack で囲む", "HStack으로 감싸기", "包裹到 HStack", "包裹到 HStack"]),
    ("ctx.wrap_groupbox", ["Wrap in GroupBox", "Envelopper dans GroupBox", "In GroupBox einschließen", "Envolver en GroupBox", "Avvolgi in GroupBox", "Envolver em GroupBox", "Обернуть в GroupBox", "تغليف في GroupBox", "GroupBox içine sar", "GroupBox で囲む", "GroupBox로 감싸기", "包裹到 GroupBox", "包裹到 GroupBox"]),
    ("ctx.move_up", ["Move Up", "Monter", "Nach oben", "Subir", "Sposta su", "Mover para cima", "Переместить вверх", "تحريك لأعلى", "Yukarı Taşı", "上へ移動", "위로 이동", "上移", "上移"]),
    ("ctx.move_down", ["Move Down", "Descendre", "Nach unten", "Bajar", "Sposta giù", "Mover para baixo", "Переместить вниз", "تحريك لأسفل", "Aşağı Taşı", "下へ移動", "아래로 이동", "下移", "下移"]),
    ("dialog.unsaved.title", ["Unsaved Changes", "Modifications non enregistrées", "Ungespeicherte Änderungen", "Cambios sin guardar", "Modifiche non salvate", "Alterações não salvas", "Несохранённые изменения", "تغييرات غير محفوظة", "Kaydedilmemiş Değişiklikler", "未保存の変更", "저장되지 않은 변경 사항", "未保存的更改", "未儲存的變更"]),
    ("dialog.cancel", ["Cancel", "Annuler", "Abbrechen", "Cancelar", "Annulla", "Cancelar", "Отмена", "إلغاء", "İptal", "キャンセル", "취소", "取消", "取消"]),
    ("dialog.dont_save", ["Don't Save", "Ne pas enregistrer", "Nicht speichern", "No guardar", "Non salvare", "Não salvar", "Не сохранять", "عدم الحفظ", "Kaydetme", "保存しない", "저장 안 함", "不保存", "不儲存"]),
    ("about.title", ["About Kit Designer", "À propos de Kit Designer", "Über Kit Designer", "Acerca de Kit Designer", "Informazioni su Kit Designer", "Sobre o Kit Designer", "О Kit Designer", "حول Kit Designer", "Kit Designer Hakkında", "Kit Designer について", "Kit Designer 정보", "关于 Kit Designer", "關於 Kit Designer"]),
    ("about.subtitle", ["GXML Visual UI Designer & Runtime Render Engine", "Concepteur visuel GXML et moteur de rendu", "Visueller GXML-Designer & Render-Engine", "Diseñador visual GXML y motor de renderizado", "Designer visuale GXML e motore di rendering", "Designer visual GXML e motor de renderização", "Визуальный редактор GXML и движок рендеринга", "مصمم واجهات GXML ومحرك العرض", "GXML Görsel Tasarımcı ve İşleme Motoru", "GXML ビジュアルUIデザイナー＆レンダーエンジン", "GXML 시각적 UI 디자이너 및 렌더 엔진", "GXML 可视化界面设计器与渲染引擎", "GXML 視覺化介面設計器與渲染引擎"]),
    ("common.close", ["Close", "Fermer", "Schließen", "Cerrar", "Chiudi", "Fechar", "Закрыть", "إغلاق", "Kapat", "閉じる", "닫기", "关闭", "關閉"]),
    ("prefs.title", ["Preferences", "Préférences", "Einstellungen", "Preferencias", "Preferenze", "Preferências", "Настройки", "التفضيلات", "Tercihler", "設定", "환경설정", "偏好设置", "偏好設定"]),
    ("prefs.lang.section", ["INTERFACE LANGUAGE", "LANGUE DE L'INTERFACE", "OBERFLÄCHENSPRACHE", "IDIOMA DE LA INTERFAZ", "LINGUA INTERFACCIA", "IDIOMA DA INTERFACE", "ЯЗЫК ИНТЕРФЕЙСА", "لغة الواجهة", "ARAYÜZ DİLİ", "表示言語", "인터페이스 언어", "界面语言", "介面語言"]),
    ("prefs.lang.label", ["Language", "Langue", "Sprache", "Idioma", "Lingua", "Idioma", "Язык", "اللغة", "Dil", "言語", "언어", "语言", "語言"]),
    ("prefs.recent.section", ["RECENT FILES", "FICHIERS RÉCENTS", "ZULETZT GEÖFFNET", "ARCHIVOS RECIENTES", "FILE RECENTI", "ARQUIVOS RECENTES", "НЕДАВНИЕ ФАЙЛЫ", "الملفات الأخيرة", "SON DOSYALAR", "最近開いたファイル", "최근 파일", "最近文件", "最近檔案"]),
    ("prefs.recent.limit_label", ["Recent files limit", "Limite de fichiers récents", "Limit zuletzt geöffneter Dateien", "Límite de archivos recientes", "Limite file recenti", "Limite de arquivos recentes", "Лимит недавних файлов", "حد الملفات الأخيرة", "Son dosya sınırı", "表示する最大件数", "최근 파일 최대 개수", "最近文件保存数量上限", "最近檔案保留數量上限"]),
    ("prefs.assoc.section", ["DEFAULT APP FOR .GXML FILES", "APPLICATION PAR DÉFAUT (.GXML)", "STANDARD-APP FÜR .GXML", "APLICACIÓN PREDETERMINADA (.GXML)", "APP PREDEFINITA PER .GXML", "APP PADRÃO PARA .GXML", "ПРИЛОЖЕНИЕ ПО УМОЛЧАНИЮ (.GXML)", "التطبيق الافتراضي لملفات .GXML", ".GXML VARSAYILAN UYGULAMASI", ".gxml の既定アプリ", ".gxml 기본 앱", ".gxml 文件默认打开方式", ".gxml 檔案預設開啟程式"]),
    ("prefs.assoc.desc", ["Register this designer binary with your OS so double-clicking .gxml files opens Kit Designer.", "Enregistrer ce concepteur comme application par défaut pour les fichiers .gxml.", "Registriert diese App beim Betriebssystem zum Öffnen von .gxml-Dateien.", "Registra esta aplicación como predeterminada para abrir archivos .gxml.", "Registra questa app come predefinita per aprire i file .gxml.", "Registra este aplicativo como padrão para abrir arquivos .gxml.", "Регистрирует программу в ОС для открытия файлов .gxml.", "تسجيل هذا البرنامج كتطبيق افتراضي لفتح ملفات .gxml.", "Bu uygulamayı .gxml dosyaları için varsayılan olarak kaydeder.", ".gxml ファイルをダブルクリックで Kit Designer で開けるように登録します。", ".gxml 파일을 두 번 클릭할 때 Kit Designer로 열리도록 등록합니다。", "将当前设计器注册为系统默认应用，双击 .gxml 文件即可打开。", "將目前的設計器註冊為系統預設應用程式，雙擊 .gxml 檔案即可開啟。"]),
    ("prefs.assoc.status", ["Status", "Statut", "Status", "Estado", "Stato", "Estado", "Статус", "الحالة", "Durum", "状態", "상태", "当前状态", "目前狀態"]),
    ("prefs.assoc.registered", ["Registered", "Enregistré", "Registriert", "Registrado", "Registrato", "Registrado", "Зарегистрировано", "مسجّل", "Kayıtlı", "登録済み", "등록됨", "已注册", "已註冊"]),
    ("prefs.assoc.not_registered", ["Not registered", "Non enregistré", "Nicht registriert", "No registrado", "Non registrato", "Não registrado", "Не зарегистрировано", "غير مسجّل", "Kayıtlı değil", "未登録", "등록되지 않음", "未注册", "未註冊"]),
    ("prefs.assoc.register_btn", ["Register as Default App (.gxml)", "Définir par défaut (.gxml)", "Als Standard-App registrieren", "Registrar como predeterminada", "Imposta come predefinita", "Registrar como padrão", "Назначить по умолчанию (.gxml)", "تعيين كتطبيق افتراضي (.gxml)", "Varsayılan Olarak Kaydet", "既定アプリとして登録", "기본 앱으로 등록", "注册为默认应用 (.gxml)", "註冊為預設程式 (.gxml)"]),
    ("prefs.assoc.unregister_btn", ["Unregister", "Désinscrire", "Entfernen", "Desregistrar", "Rimuovi", "Remover", "Отменить регистрацию", "إلغاء التسجيل", "Kaydı Kaldır", "登録解除", "등록 해제", "取消注册", "取消註冊"]),
    ("menu.app", ["Kit Designer", "Kit Designer", "Kit Designer", "Kit Designer", "Kit Designer", "Kit Designer", "Kit Designer", "Kit Designer", "Kit Designer", "Kit Designer", "Kit Designer", "Kit Designer", "Kit Designer"]),
    ("menu.prefs", ["Preferences…", "Préférences…", "Einstellungen…", "Preferencias…", "Preferenze…", "Preferências…", "Настройки…", "التفضيلات…", "Tercihler…", "設定…", "환경설정…", "偏好设置…", "偏好設定…"]),
    ("menu.services", ["Services", "Services", "Dienste", "Servicios", "Servizi", "Serviços", "Службы", "الخدمات", "Servisler", "サービス", "서비스", "服务", "服務"]),
    ("menu.quit", ["Quit Kit Designer", "Quitter Kit Designer", "Kit Designer beenden", "Salir de Kit Designer", "Esci da Kit Designer", "Sair do Kit Designer", "Завершить Kit Designer", "إنهاء Kit Designer", "Kit Designer'dan Çık", "Kit Designer を終了", "Kit Designer 종료", "退出 Kit Designer", "結束 Kit Designer"]),
];
