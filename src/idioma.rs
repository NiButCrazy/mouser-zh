//! Todos los textos que ve la gente, en español, en inglés y en chino.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Idioma {
    Espanol,
    Ingles,
    Chino,
}

pub struct Textos {
    pub lema: &'static str,
    pub activo: &'static str,
    pub en_pausa: &'static str,
    pub vertical: &'static str,
    pub horizontal: &'static str,
    pub pixeles: &'static str,
    pub diagonal: &'static str,
    pub mover: &'static str,
    pub linea_guia: &'static str,
    pub arranque: &'static str,
    pub saltar: &'static str,
    pub pie: &'static str,

    pub guia_titulo: &'static str,
    pub guia_esta: &'static str,
    pub guia_otra: &'static str,
    pub guia_pasos: [&'static str; 3],

    pub guardado: &'static str,
    pub quedo_en_pausa: &'static str,
    pub quedo_activo: &'static str,
    pub arrancara: &'static str,
    pub no_arrancara: &'static str,
    pub diagonal_imposible: &'static str,
    pub falta_monitor: &'static str,
    pub sin_guia: &'static str,
    pub sin_enganche: &'static str,
    /// Estos terminan con el motivo que da Windows.
    pub sin_guardar: &'static str,
    pub sin_cambiar_arranque: &'static str,
    pub sin_arrancar: &'static str,

    pub icono_activo: &'static str,
    pub icono_pausa: &'static str,
    pub icono_sin_enganche: &'static str,
    pub atajo: &'static str,
    pub acomodar: &'static str,
    pub idioma: &'static str,
    pub idioma_automatico: &'static str,
    pub salir: &'static str,

    coma: char,
}

static ESPANOL: Textos = Textos {
    lema: "Acomodá las pantallas como están en tu mesa: el cursor va a cruzar a la misma altura.",
    activo: "Activo",
    en_pausa: "En pausa",
    vertical: "vertical",
    horizontal: "horizontal",
    pixeles: "píxeles",
    diagonal: "Diagonal en pulgadas",
    mover: "Mover de a 1 mm",
    linea_guia: "Ajustar con la línea guía",
    arranque: "Iniciar con Windows",
    saltar: "Si al lado no hay pantalla, saltar a la más cercana",
    pie: "Al cerrar esta ventana, Mouser sigue funcionando junto al reloj.",

    guia_titulo: "Mouser, línea guía",
    guia_esta: "Estás moviendo la línea de esta pantalla",
    guia_otra: "Tab: mover la de esta",
    guia_pasos: [
        "Llevá el mouse al borde entre las dos pantallas y mirá las líneas:",
        "si quedan cortadas, usá ↑ y ↓ o la rueda hasta que sigan derecho.",
        "Con Mayús, de a poquito.  Enter guarda.  Esc cancela.",
    ],

    guardado: "Guardado.",
    quedo_en_pausa: "En pausa: el cursor cruza como lo hace Windows.",
    quedo_activo: "Activo: el cursor cruza a la misma altura.",
    arrancara: "Mouser va a arrancar con Windows.",
    no_arrancara: "Mouser ya no arranca con Windows.",
    diagonal_imposible: "La diagonal va en pulgadas, entre 5 y 120. Quedó la anterior.",
    falta_monitor: "Hace falta un segundo monitor conectado.",
    sin_guia: "Windows no dejó mostrar la línea guía.",
    sin_enganche: "Windows no le deja ver el mouse a Mouser. Sigue intentando…",
    sin_guardar: "Quedó funcionando, pero no se pudo guardar:",
    sin_cambiar_arranque: "Windows no dejó cambiarlo:",
    sin_arrancar: "Mouser no pudo arrancar:",

    icono_activo: "Mouser, activo",
    icono_pausa: "Mouser, en pausa",
    icono_sin_enganche: "Mouser no está funcionando. Sigue intentando…",
    atajo: "Ctrl+Alt+Mayús+M",
    acomodar: "Acomodar las pantallas…",
    idioma: "Idioma (Language)",
    idioma_automatico: "El de Windows",
    salir: "Salir",

    coma: ',',
};

static INGLES: Textos = Textos {
    lema: "Arrange the screens as they sit on your desk: the cursor will cross at the same height.",
    activo: "Active",
    en_pausa: "Paused",
    vertical: "portrait",
    horizontal: "landscape",
    pixeles: "pixels",
    diagonal: "Diagonal in inches",
    mover: "Move by 1 mm",
    linea_guia: "Adjust with the guide line",
    arranque: "Start with Windows",
    saltar: "If there is no screen alongside, jump to the nearest",
    pie: "When you close this window, Mouser keeps running next to the clock.",

    guia_titulo: "Mouser, guide line",
    guia_esta: "You are moving this screen's line",
    guia_otra: "Tab: move this one instead",
    guia_pasos: [
        "Go to the edge between the two screens and look at the lines:",
        "if they break, use ↑ and ↓ or the wheel until they run straight.",
        "Hold Shift for tiny steps.  Enter saves.  Esc cancels.",
    ],

    guardado: "Saved.",
    quedo_en_pausa: "Paused: the cursor crosses the way Windows does it.",
    quedo_activo: "Active: the cursor crosses at the same height.",
    arrancara: "Mouser will start with Windows.",
    no_arrancara: "Mouser will no longer start with Windows.",
    diagonal_imposible: "The diagonal goes in inches, from 5 to 120. The previous one was kept.",
    falta_monitor: "You need a second monitor connected.",
    sin_guia: "Windows could not show the guide line.",
    sin_enganche: "Windows is not letting Mouser see the mouse. Still trying…",
    sin_guardar: "It is working, but it could not be saved:",
    sin_cambiar_arranque: "Windows did not allow the change:",
    sin_arrancar: "Mouser could not start:",

    icono_activo: "Mouser, active",
    icono_pausa: "Mouser, paused",
    icono_sin_enganche: "Mouser is not working. Still trying…",
    atajo: "Ctrl+Alt+Shift+M",
    acomodar: "Arrange the screens…",
    idioma: "Language (Idioma)",
    idioma_automatico: "Same as Windows",
    salir: "Exit",

    coma: '.',
};

static CHINO: Textos = Textos {
    lema: "按显示器在桌面上的实际位置摆放：光标会以同一高度跨屏。",
    activo: "启用",
    en_pausa: "暂停",
    vertical: "竖向",
    horizontal: "横向",
    pixeles: "像素",
    diagonal: "对角线（英寸）",
    mover: "每次移动 1 毫米",
    linea_guia: "用引导线校准",
    arranque: "随 Windows 启动",
    saltar: "如果旁边没有显示器，跳到最近的一台",
    pie: "关闭此窗口后，Mouser 会继续在时钟旁运行。",

    guia_titulo: "Mouser 引导线",
    guia_esta: "你正在移动这台显示器的引导线",
    guia_otra: "按 Tab 改为移动这台",
    guia_pasos: [
        "把鼠标移到两块屏幕的交界处，观察两条引导线：",
        "如果没有对齐，用 ↑ 和 ↓ 或滚轮调整，直到它们连成直线。",
        "按住 Shift 可微调。Enter 保存，Esc 取消。",
    ],

    guardado: "已保存。",
    quedo_en_pausa: "已暂停：光标按 Windows 的方式跨屏。",
    quedo_activo: "已启用：光标会以相同高度跨屏。",
    arrancara: "Mouser 将随 Windows 启动。",
    no_arrancara: "Mouser 将不再随 Windows 启动。",
    diagonal_imposible: "对角线以英寸为单位，范围为 5 到 120。已保留原数值。",
    falta_monitor: "需要连接第二台显示器。",
    sin_guia: "Windows 无法显示引导线。",
    sin_enganche: "Windows 不允许 Mouser 查看鼠标。仍在重试…",
    sin_guardar: "仍在运行，但无法保存：",
    sin_cambiar_arranque: "Windows 不允许此更改：",
    sin_arrancar: "Mouser 无法启动：",

    icono_activo: "Mouser，已启用",
    icono_pausa: "Mouser，已暂停",
    icono_sin_enganche: "Mouser 未在运行。仍在重试…",
    atajo: "Ctrl+Alt+Shift+M",
    acomodar: "调整屏幕排列…",
    idioma: "语言 (Language)",
    idioma_automatico: "跟随 Windows",
    salir: "退出",

    coma: '.',
};

impl Idioma {
    /// A partir del identificador de idioma de Windows: español de cualquier país, chino de
    /// cualquier región, y si no, inglés.
    pub fn de_windows(id: u16) -> Self {
        const LANG_SPANISH: u16 = 0x0A;
        const LANG_CHINESE: u16 = 0x04;
        match id & 0x3FF {
            LANG_SPANISH => Self::Espanol,
            LANG_CHINESE => Self::Chino,
            _ => Self::Ingles,
        }
    }

    pub fn textos(self) -> &'static Textos {
        match self {
            Self::Espanol => &ESPANOL,
            Self::Ingles => &INGLES,
            Self::Chino => &CHINO,
        }
    }
}

impl Textos {
    /// Con un decimal, si hace falta.
    pub fn numero(&self, n: f64) -> String {
        let t = format!("{n:.1}");
        t.strip_suffix(".0").unwrap_or(&t).replace('.', self.coma.encode_utf8(&mut [0; 4]))
    }

    /// Lo escrito hasta ahora en la diagonal, con una letra más. Punto y coma valen lo mismo.
    pub fn agregar(&self, texto: &mut String, c: char) {
        let c = if c.is_ascii_digit() { c } else { self.coma };
        if texto.len() < 6 && !(c == self.coma && texto.contains(c)) {
            texto.push(c);
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn cual_toca() {
        for id in [0x0C0A, 0x080A, 0x140A, 0x540A] {
            assert_eq!(Idioma::de_windows(id), Idioma::Espanol); // España, México, Costa Rica, EE. UU.
        }
        for id in [0x0409, 0x0416, 0x0407, 0] {
            assert_eq!(Idioma::de_windows(id), Idioma::Ingles);
        }
        // 简体、繁体、香港、新加坡的中文都算中文。
        for id in [0x0804, 0x0404, 0x0C04, 0x1004] {
            assert_eq!(Idioma::de_windows(id), Idioma::Chino);
        }
    }

    #[test]
    fn numeros() {
        let (es, en, zh) =
            (Idioma::Espanol.textos(), Idioma::Ingles.textos(), Idioma::Chino.textos());
        assert_eq!(
            (es.numero(26.7), en.numero(26.7), zh.numero(26.7)),
            ("26,7".into(), "26.7".into(), "26.7".into())
        );
        assert_eq!(
            (es.numero(27.0), en.numero(27.0), zh.numero(27.0)),
            ("27".into(), "27".into(), "27".into())
        );
        for (t, bien) in [(es, "31,5"), (en, "31.5"), (zh, "31.5")] {
            for escrito in ["31,5", "31.5", "31.,5"] {
                let mut s = String::new();
                escrito.chars().for_each(|c| t.agregar(&mut s, c));
                assert_eq!(s, bien);
            }
        }
        // En chino la coma y el punto son lo mismo: el punto es el separador decimal.
        let mut s = String::new();
        "31,5".chars().for_each(|c| zh.agregar(&mut s, c));
        assert_eq!(s, "31.5");
    }
}
