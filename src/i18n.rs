#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Language {
    English,
    Arabic,
}

impl Language {
    pub fn rtl(self) -> bool {
        matches!(self, Self::Arabic)
    }
}

pub fn face_name(language: Language, id: usize) -> &'static str {
    let key = match id {
        0 => "Front",
        1 => "Right face",
        2 => "Back",
        3 => "Left face",
        4 => "Lid",
        _ => "Base",
    };
    tr(language, key)
}

pub fn tr(language: Language, key: &str) -> &str {
    if language == Language::English {
        return match key {
            "Right face" => "Right",
            "Left face" => "Left",
            "Camera top" => "Top",
            _ => key,
        };
    }
    match key {
        "Carton studio" => "استوديو الكرتون",
        "Undo" => "تراجع",
        "Export PNG" => "تصدير PNG",
        "Save" => "حفظ",
        "Save As" => "حفظ باسم",
        "Open" => "فتح",
        "New" => "جديد",
        "CARTON   /   OUTSIDE SIZE" => "الكرتون   /   المقاس الخارجي",
        "Width" => "العرض",
        "Depth" => "العمق",
        "Height" => "الارتفاع",
        "ARTWORK   /   FLAT VIEW" => "التصميم   /   العرض المسطح",
        "Front" => "أمامي",
        "Right face" => "أيمن",
        "Back" => "خلفي",
        "Left face" => "أيسر",
        "Lid" => "الغطاء",
        "Base" => "القاعدة",
        "Place image..." => "وضع صورة...",
        "Wrap front onto right side" => "تمديد الواجهة إلى الجانب الأيمن",
        "Import diecut PDF/SVG/DXF..." => "استيراد قالب قص PDF/SVG/DXF...",
        "Diecut reference" => "مرجع قالب القص",
        "Reference only / not folded geometry" => "مرجع بصري فقط / ليس هندسة طي تلقائية",
        "Remove reference" => "إزالة المرجع",
        "Reference scale" => "مقياس المرجع",
        "Imported diecut reference" => "تم استيراد مرجع قالب القص",
        "Import a reverse-tuck diecut first" => "استورد قالب قص ريفرس تك أولاً",
        "Apply artwork sheet..." => "تطبيق صفحة التصميم...",
        "Detects reverse-tuck panels, warps a flat artwork sheet onto them, and replaces the carton artwork." => "يكتشف أوجه الريفرس تك، يحوّل صفحة التصميم المسطحة عليها، ويستبدل تصميم العلبة.",
        "Reverse-tuck artwork applied" => "تم تطبيق تصميم الريفرس تك",
        "Reverse-tuck structure detected" => "تم التعرف على بنية الريفرس تك",
        "Reverse-tuck panels not recognized" => "لم يتم التعرف على أوجه الريفرس تك",
        "Diecut library" => "مكتبة قوالب القص",
        "Starter references / confirm production geometry" => "مراجع بداية / أكّد هندسة الإنتاج",
        "Load" => "تحميل",
        "Loaded diecut library reference" => "تم تحميل مرجع من مكتبة القوالب",
        "Open library and licensing guide" => "فتح دليل المكتبة والترخيص",
        "Artwork angle" => "زاوية التصميم",
        "diecut reference only" => "مرجع قالب القص فقط",
        "Artwork scale" => "حجم التصميم",
        "Left" => "يسار",
        "Mid" => "وسط",
        "Right" => "يمين",
        "Top" => "أعلى",
        "Rotate 90" => "تدوير 90",
        "Fit" => "ملاءمة",
        "Clear" => "مسح",
        "Blank carton" => "علبة فارغة",
        "Load sample" => "تحميل المثال",
        "PROJECT VARIANTS" => "نسخ المشروع",
        "Duplicate" => "نسخ",
        "Name" => "الاسم",
        "CAMERA" => "الكاميرا",
        "Angle" => "زاوية",
        "Camera top" => "من الأعلى",
        "Orbit" => "الدوران",
        "Elevation" => "ميل الكاميرا",
        "Zoom" => "التقريب",
        "Save view" => "حفظ الزاوية",
        "Recall" => "استرجاع",
        "PAPER & LIGHT" => "الورق والإضاءة",
        "Material" => "الخامة",
        "SBS whiteboard" => "كرتون أبيض SBS",
        "Natural kraft" => "كرافت طبيعي",
        "Recycled greyboard" => "كرتون رمادي معاد تدويره",
        "Premium black board" => "كرتون أسود فاخر",
        "Microflute kraft" => "كرافت مموج رقيق",
        "Materials set starting values." => "الخامات تضبط قيم البداية.",
        "Confirm printer specifications." => "أكّد مواصفات المطبعة.",
        "Matte" => "مطفي",
        "Satin" => "ساتان",
        "Light direction" => "اتجاه الضوء",
        "Contact shadow" => "ظل التلامس",
        "Softness" => "النعومة",
        "BACKGROUND" => "الخلفية",
        "Transparent PNG" => "PNG شفاف",
        "Print file" => "ملف الطباعة",
        "Straight tuck end" => "علبة بألسنة مستقيمة",
        "Open-top carton" => "علبة مفتوحة من الأعلى",
        "Sleeve" => "غلاف كرتوني منزلق",
        "Edge distances" => "مسافات الحواف",
        "Centre and fill bleed" => "توسيط وتغطية امتداد الطباعة",
        "Bleed requires more than 5x scale" => "تغطية الامتداد تتطلب تكبيراً يتجاوز خمسة أضعاف",
        "Red: check edge. Teal: safe area. Negative: beyond trim." => "الأحمر: راجع الحافة. الفيروزي: المساحة الآمنة. السالب: خارج القص.",
        "Printer profile" => "إعدادات المطبعة",
        "Crease correction per panel" => "تصحيح مسافة الطي لكل وجه",
        "Save profile" => "حفظ الإعدادات",
        "Load profile" => "فتح الإعدادات",
        "Paper thickness" => "سماكة الورق",
        "Export SVG..." => "تصدير SVG...",
        "Export DXF..." => "تصدير DXF...",
        "Export PDF..." => "تصدير PDF...",
        "Export STL..." => "تصدير STL...",
        "Bleed" => "امتداد الطباعة",
        "Safe margin" => "هامش الأمان",
        "Flap clearance" => "خلوص الألسنة",
        "Corner radius" => "نصف قطر الزوايا",
        "Glue flap" => "لسان اللصق",
        "0 = automatic" => "0 = تلقائي",
        "Die geometry valid" => "هندسة القالب صالحة",
        "Production warning" => "تحذير إنتاجي",
        "Manufacturing defaults are a starting point. Confirm clearance, crease and glue-flap measurements with the printer or die maker." => {
            "الإعدادات التصنيعية نقطة بداية. أكّد الخلوص وخطوط التجعيد وقياس لسان اللصق مع المطبعة أو صانع القالب."
        }
        "Low print resolution" => "دقة الطباعة منخفضة",
        "Print resolution" => "دقة الطباعة",
        "Check bleed and edges" => "راجع امتداد الطباعة والحواف",
        "Entered sizes are inside measurements" => "المقاسات المدخلة داخلية",
        "Drag artwork on a face / Empty drag orbits / Ctrl+scroll scales / Shift+scroll rotates" => {
            "اسحب التصميم على الوجه / السحب في الفراغ يدوّر الكاميرا / Ctrl+العجلة للحجم / Shift+العجلة للتدوير"
        }
        "Recovered autosaved work" => "تم استرجاع العمل المحفوظ تلقائياً",
        "Sample carton   /   Sora Coffee" => "علبة مثال   /   قهوة سورا",
        "New blank carton" => "علبة فارغة جديدة",
        "Duplicated variant" => "تم نسخ النسخة",
        "Undid last change" => "تم التراجع عن آخر تعديل",
        "Camera saved in project" => "تم حفظ زاوية الكاميرا في المشروع",
        "FOLDING" => "الطي",
        "Fold amount" => "مقدار الطي",
        "0 is the open layout and 1 is the closed carton" => {
            "0 هو المخطط المفتوح و1 هو العلبة المغلقة"
        }
        "Export folding strip..." => "تصدير شريط الطي...",
        "Save four snapshots from open layout to closed carton" => "احفظ أربع لقطات من المخطط المفتوح إلى العلبة المغلقة",
        "Templates" => "القوالب",
        "TEMPLATE STUDIO" => "استوديو القوالب",
        "Arabic and Latin text. Edit individual faces after applying." => "نصوص عربية ولاتينية. يمكن تعديل كل وجه بعد تطبيق القالب.",
        "Edit template layers" => "تعديل طبقات القالب",
        "Export artwork SVG" => "تصدير التصميم SVG",
        "No badge" => "بلا شارة",
        "Circle" => "دائرة",
        "Square" => "مربع",
        "Reset draft" => "إلغاء التعديلات",
        "Primary" => "اللون الأساسي",
        "Paper" => "الورق",
        "Accent" => "اللون المميز",
        "Brand" => "العلامة",
        "Product" => "المنتج",
        "Carton size presets" => "مقاسات كرتون جاهزة",
        "Small carton" => "كرتون صغير",
        "Medium carton" => "كرتون متوسط",
        "Tall carton" => "كرتون طويل",
        "Wide carton" => "كرتون عريض",
        "Apply scene" => "تطبيق على العلبة",
        "Apply face" => "تطبيق على الوجه",
        "Applied template" => "تم تطبيق القالب",
        "Template licensing" => "ترخيص القوالب",
        "Photos use the Unsplash License, which permits commercial use. Templates transform the photos with layout, color and typography. Do not extract or redistribute the photos as a standalone stock library. Montserrat font: SIL Open Font License." => {
            "الصور خاضعة لرخصة Unsplash التي تسمح بالاستخدام التجاري. تحوّل القوالب الصور بالتخطيط واللون والخط. لا تستخرج الصور أو تعيد توزيعها كمكتبة صور مستقلة. خط Montserrat: رخصة الخط المفتوح SIL."
        }
        _ => key,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arabic_translations_cover_interface_keys() {
        for key in [
            "Undo",
            "Export PNG",
            "Width",
            "Wrap front onto right side",
            "PROJECT VARIANTS",
            "CAMERA",
            "Transparent PNG",
            "FOLDING",
            "Fold amount",
            "Flap clearance",
            "Corner radius",
            "Glue flap",
            "0 = automatic",
            "Die geometry valid",
            "Production warning",
            "Templates",
            "TEMPLATE STUDIO",
            "Material",
            "Materials set starting values.",
            "Confirm printer specifications.",
            "Natural kraft",
            "Microflute kraft",
            "Apply scene",
            "Template licensing",
            "Import diecut PDF/SVG/DXF...",
            "Apply artwork sheet...",
            "Reverse-tuck artwork applied",
            "Diecut library",
            "Export folding strip...",
        ] {
            assert_ne!(tr(Language::Arabic, key), key);
        }
        assert!(Language::Arabic.rtl());
        assert!(!Language::English.rtl());
    }
}
