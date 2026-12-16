"""Gera print.png e demo.gif do ARA 234 com PIL (roxo/rosa escuro)."""
import os
from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "assets")
os.makedirs(RAIZ, exist_ok=True)
FUNDO, CARTAO, ROXO, ROSA, TEXTO, SUAVE = (
    (22, 10, 30), (58, 26, 84), (192, 132, 252), (244, 114, 182),
    (247, 236, 255), (205, 169, 232))


def fonte(tamanho, negrito=False):
    nome = ("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if negrito
            else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf")
    return ImageFont.truetype(nome, tamanho) if os.path.exists(nome) \
        else ImageFont.load_default()


BARRACAS = [("Ana", "Doces", 0), ("Beto", "Livros", 0), ("Cida", "Plantas", 0),
            ("Iris*", "Velas", 1), ("Davi", "Brechó", 0), ("Elisa", "Madeira", 0),
            ("João*", "Mel", 1), ("Fabio", "Queijos", 0), ("", "", 2),
            ("Gabi", "Bijuterias", 0), ("Heitor", "Vinil", 0), ("", "", 2)]


def cena(progresso=1.0):
    img = Image.new("RGB", (1200, 750), FUNDO)
    d = ImageDraw.Draw(img)
    d.ellipse([-260, -340, 420, 260], fill=(76, 29, 149))
    d.ellipse([880, -300, 1440, 220], fill=(131, 24, 67))
    d.text((48, 36), "ARA 234 · Feiras & Bazares", font=fonte(30, True), fill=TEXTO)
    for i, rotulo in enumerate(["Mapa de barracas", "Escala", "Fila de espera"]):
        x = 640 + i * 172
        d.rounded_rectangle([x, 30, x + 160, 74], 22,
                            fill=ROSA if i == 0 else CARTAO)
        d.text((x + 80, 52), rotulo, font=fonte(16, i == 0),
               fill=(42, 10, 46) if i == 0 else SUAVE, anchor="mm")
    d.rounded_rectangle([48, 104, 760, 268], 28, fill=CARTAO)
    d.text((84, 128), "FEIRA DA PRAÇA · OCUPAÇÃO", font=fonte(19), fill=SUAVE)
    d.text((84, 156), f"{round(83 * progresso)}%", font=fonte(88, True), fill=ROSA)
    d.rounded_rectangle([792, 104, 1152, 268], 28, fill=CARTAO)
    d.text((828, 128), "CÉLULAS LIVRES", font=fonte(19), fill=SUAVE)
    d.text((828, 156), "2", font=fonte(88, True), fill=ROXO)
    reveladas = round(len(BARRACAS) * progresso)
    for i, (nome, produto, tipo) in enumerate(BARRACAS):
        l, c = divmod(i, 4)
        x, y = 48 + c * 282, 300 + l * 140
        if i >= reveladas:
            d.rounded_rectangle([x, y, x + 262, y + 120], 20, outline=CARTAO, width=2)
            continue
        if tipo == 2:
            d.rounded_rectangle([x, y, x + 262, y + 120], 20,
                                outline=SUAVE, width=2)
            d.text((x + 131, y + 60), "·", font=fonte(44, True),
                   fill=SUAVE, anchor="mm")
            continue
        d.rounded_rectangle([x, y, x + 262, y + 120], 20, fill=CARTAO,
                            outline=ROSA if tipo == 1 else ROXO, width=2)
        d.text((x + 22, y + 18), nome, font=fonte(26, True), fill=TEXTO)
        d.text((x + 22, y + 56), produto, font=fonte(19), fill=SUAVE)
        d.rounded_rectangle([x + 22, y + 86, x + 108, y + 108], 11,
                            fill=(90, 30, 70))
        d.text((x + 65, y + 97), "turno", font=fonte(14, True),
               fill=ROSA, anchor="mm")
    return img


cena(1.0).save(os.path.join(RAIZ, "print.png"))
quadros = [cena(p / 11) for p in range(12)]
quadros[0].save(os.path.join(RAIZ, "demo.gif"), save_all=True,
                append_images=quadros[1:], duration=140, loop=0)
print("print.png e demo.gif gerados")
