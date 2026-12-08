"""Gera native/src/controle_arte.rs a partir de desenho.py.

    python3 tools/controles/gerar.py            # escreve o .rs
    python3 tools/controles/gerar.py previa.png # e uma prévia ampliada
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import desenho as d  # noqa: E402
import teclado as t  # noqa: E402

CHARS = "0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ!#$%&()*+,-./:;<=>?@[]^_{|}~"
PECAS = "abcdefghijklmnop"  # A B X Y LB RB LT RT L3 R3 START BACK UP DOWN LEFT RIGHT

RAIZ = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))


def emite(nome, pic):
    cores = []
    linhas, pecas = [], []
    for y in range(d.H):
        lp, lq = "", ""
        for x in range(d.W):
            c = pic.c[y][x]
            if c is None:
                lp += " "
            else:
                if c not in cores:
                    cores.append(c)
                lp += CHARS[cores.index(c)]
            p = pic.p[y][x]
            if p == 0 or c is None:
                lq += "."
            else:
                ch = PECAS[p - 1]
                lq += ch.upper() if (x, y) in pic.g else ch
        linhas.append(lp)
        pecas.append(lq)
    assert len(cores) <= len(CHARS), len(cores)
    out = ["#[rustfmt::skip]", f"pub const {nome}: Arte = Arte {{",
           "    cores: &[",
           *[f"        0x{r:02x}{g:02x}{b:02x}," for r, g, b in cores],
           "    ],",
           "    px: &["]
    out += [f'        "{l}",' for l in linhas]
    out += ["    ],", "    pecas: &["]
    out += [f'        "{l}",' for l in pecas]
    out += ["    ],", "};", ""]
    return "\n".join(out)


def emite_teclado(pic):
    cores, vks = [], []
    linhas, teclas = [], []
    for y in range(t.H):
        lp, lq = "", ""
        for x in range(t.W):
            c = pic.c[y][x]
            if c is None:
                lp += " "
                lq += "."
                continue
            if c not in cores:
                cores.append(c)
            lp += CHARS[cores.index(c)]
            k = pic.k[y][x]
            if k == 0 or c == d.INKL:
                lq += "."
            else:
                if k not in vks:
                    vks.append(k)
                lq += CHARS[vks.index(k)]
        linhas.append(lp)
        teclas.append(lq)
    assert len(cores) <= len(CHARS) and len(vks) <= len(CHARS)
    out = ["/// O teclado (65%) e o mouse. `teclas`: a tecla de cada pixel ('.' =",
           "/// nenhuma; os outros apontam para `vks` na ordem de CHARS).",
           "#[rustfmt::skip]",
           "pub const TECLADO: Teclado = Teclado {",
           "    cores: &[", *[f"        0x{r:02x}{g:02x}{b:02x}," for r, g, b in cores], "    ],",
           "    vks: &[" + ", ".join(f"0x{v:02x}" for v in vks) + "],",
           "    px: &["]
    out += [f'        "{l}",' for l in linhas]
    out += ["    ],", "    teclas: &["]
    out += [f'        "{l}",' for l in teclas]
    out += ["    ],", "};", ""]
    return "\n".join(out)


def main():
    head = f"""//! Gerado por tools/controles/gerar.py (não editar à mão).
//! Os dois controles e o teclado da tela de Controles, {d.W} x {d.H} pixels. Arte nossa.
//! `px`: um caractere por pixel (espaço = vazio; os outros apontam para
//! `cores` na ordem de CHARS). `pecas`: o botão de cada pixel ('.' = nenhum,
//! "{PECAS}" = A B X Y LB RB LT RT L3 R3 Start Back cima baixo esquerda
//! direita; maiúscula = o desenho da letra ou do símbolo).

pub const W: i32 = {d.W};
pub const H: i32 = {d.H};
pub const CHARS: &str = {CHARS!r};
pub const PECAS: &str = "{PECAS}";

pub struct Arte {{
    pub cores: &'static [u32],
    pub px: &'static [&'static str],
    pub pecas: &'static [&'static str],
}}

"""
    head = head.replace("CHARS: &str = '", 'CHARS: &str = "').replace("~'", '~"')
    head += f"""pub const TECLADO_W: i32 = {t.W};
pub const TECLADO_H: i32 = {t.H};

pub struct Teclado {{
    pub cores: &'static [u32],
    pub vks: &'static [u16],
    pub px: &'static [&'static str],
    pub teclas: &'static [&'static str],
}}

"""
    src = (head + emite("XBOX", d.xbox()) + "\n" + emite("PLAYSTATION", d.ps()) + "\n"
           + emite_teclado(t.teclado()))
    with open(os.path.join(RAIZ, "native", "src", "controle_arte.rs"), "w") as f:
        f.write(src)
    if len(sys.argv) > 1:
        from PIL import Image
        a, b = d.render(d.xbox()), d.render(d.ps())
        c = Image.new("RGB", (a.width * 2 + 20, a.height), (0, 0, 0))
        c.paste(a, (0, 0)); c.paste(b, (a.width + 20, 0))
        c.save(sys.argv[1])


if __name__ == "__main__":
    main()
