#!/usr/bin/env python3
"""Desenha logo.svg, print.png e demo.gif do ARA 695 (piluleiro semanal
de plástico com compartimentos coloridos) usando só PIL."""
import os

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ASSETS = os.path.join(RAIZ, "assets")
os.makedirs(ASSETS, exist_ok=True)

CORES = ["#f2b8c6", "#f6d3a7", "#f9ec9e", "#bfe6cd", "#a8d8ea", "#c3b8ea", "#f2b8d8"]
DIAS = ["SEG", "TER", "QUA", "QUI", "SEX", "SÁB", "DOM"]

LOGO = """<svg xmlns="http://www.w3.org/2000/svg" width="240" height="240" viewBox="0 0 240 240">
<rect width="240" height="240" rx="36" fill="#dcebe6"/>
<rect x="14" y="66" width="212" height="104" rx="18" fill="#f4f8f7"/>
""" + "".join(
    f'<rect x="{22 + i * 29}" y="76" width="25" height="84" rx="9" fill="{c}"/>'
    for i, c in enumerate(CORES)) + """
<rect x="58" y="98" width="34" height="15" rx="7" fill="#f6c3d0"/>
<path d="M75 98h10a7 7 0 0 1 0 15H75z" fill="#c94f6d"/>
<rect x="118" y="112" width="34" height="15" rx="7" fill="#bcdcf2"/>
<path d="M135 112h10a7 7 0 0 1 0 15h-10z" fill="#2e7fb8"/>
<text x="120" y="214" text-anchor="middle" font-family="Verdana,sans-serif" font-size="26" fill="#23403a">ARA 695</text>
</svg>
"""


def fonte(tam):
    for caminho in ("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
                    "/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf"):
        if os.path.exists(caminho):
            return ImageFont.truetype(caminho, tam)
    return ImageFont.load_default()


def pilula(d, x, y, cor_clara, cor_escura):
    d.rounded_rectangle([x, y, x + 52, y + 24], 12, fill=cor_clara)
    d.pieslice([x + 28, y, x + 52, y + 24], -90, 90, fill=cor_escura)
    d.rectangle([x + 26, y, x + 40, y + 24], fill=cor_escura)


def cena(fase):
    """fase 0..5: compartimento de terça abre e as pílulas vão sumindo (feito)."""
    img = Image.new("RGB", (1200, 700), "#dcebe6")
    d = ImageDraw.Draw(img)
    d.text((36, 28), "ARA 695 · Automações de Saúde", font=fonte(36), fill="#23403a")
    d.text((36, 74), "remédio, água e movimento no seu ritmo — sem prescrever nada",
           font=fonte(22), fill="#4c6f66")
    d.rounded_rectangle([40, 140, 1160, 520], 26, fill="#f4f8f7")
    for i, (dia, cor) in enumerate(zip(DIAS, CORES)):
        x = 62 + i * 156
        aberto = i == 1 and fase >= 1
        d.rounded_rectangle([x, 168, x + 140, 492], 16, fill=cor,
                            outline="#23403a" if i == 1 else "#ffffff",
                            width=5 if i == 1 else 2)
        d.text((x + 38, 184), dia, font=fonte(26), fill="#17302a")
        restantes = 4
        if i == 1:
            restantes = max(0, 4 - max(0, fase - 1))
        pares = [("#f6c3d0", "#c94f6d"), ("#bcdcf2", "#2e7fb8"),
                 ("#8fd0a8", "#3e9c5f"), ("#ffffff", "#e0a83c")]
        for j in range(restantes):
            pilula(d, x + 44, 250 + j * 56, *pares[j])
        if i == 1 and fase >= 5:
            d.text((x + 22, 330), "✓ dia feito", font=fonte(22), fill="#256b3f")
        if aberto:
            d.polygon([(x, 168), (x + 140, 168), (x + 110, 128), (x + 30, 128)],
                      fill="#ffffff", outline="#b9cdc6")
    d.rounded_rectangle([40, 548, 1160, 640], 14, fill="#fff7e0", outline="#d9a62b", width=3)
    d.text((64, 566), "⚠ Não prescreve, não diagnostica e não substitui profissional de saúde.",
           font=fonte(24), fill="#6b5410")
    d.text((64, 600), "Só lembra os horários que você mesmo configurou.",
           font=fonte(21), fill="#6b5410")
    return img


def main():
    with open(os.path.join(ASSETS, "logo.svg"), "w", encoding="utf-8") as f:
        f.write(LOGO)
    cena(3).save(os.path.join(ASSETS, "print.png"))
    quadros = [cena(f) for f in range(6)]
    quadros[0].save(os.path.join(ASSETS, "demo.gif"), save_all=True,
                    append_images=quadros[1:] + [quadros[-1]] * 2,
                    duration=650, loop=0)
    print("assets do ara695 gerados")


if __name__ == "__main__":
    main()
