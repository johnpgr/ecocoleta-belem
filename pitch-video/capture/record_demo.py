"""Record the screen takes of scenes s09 to s14 from the running app.

Usage (backend on 127.0.0.1:8000 with a throwaway database, frontend on localhost:5173):
    python record_demo.py <media_dir> <record_dir> [scene id ...]

Each scene is one take in its own browser window at 1920x1080. Before the scene starts the
script sets the page up off camera; then it plays the scene's actions at fixed times, in
seconds after the scene's content starts, taken from the narration's word timings
(`data/narration/`, voice at 0.4 s). A small magenta square flashes 0.8 s before the scene
starts; its frame in the video gives the exact start, written to `<record_dir>/<scene>.json`.
"""
import json
import math
import pathlib
import subprocess
import sys
import time

from playwright.sync_api import Page, sync_playwright

APP = "http://localhost:5173"
VIEWPORT = {"width": 1920, "height": 1080}
VOICE_START = 0.4
FLASH_LEAD = 0.8
FLASH_SECONDS = 0.15
MAGENTA = (255, 0, 255)

# A drawn cursor: headless Chromium records no pointer. It follows the real mouse events and
# shows a ring on each press.
CURSOR_SCRIPT = """
(() => {
  const install = () => {
    if (document.getElementById('rec-cursor')) return;
    const cursor = document.createElement('div');
    cursor.id = 'rec-cursor';
    cursor.innerHTML = '<svg width="30" height="30" viewBox="0 0 24 24"><path d="M3 2l7.5 19 2.6-7.9L21 10.5z" fill="#111" stroke="#fff" stroke-width="1.6" stroke-linejoin="round"/></svg>';
    cursor.style.cssText = 'position:fixed;left:0;top:0;z-index:2147483647;pointer-events:none;display:none;transform-origin:3px 2px;transition:transform 90ms ease-out';
    const ring = document.createElement('div');
    ring.style.cssText = 'position:fixed;width:44px;height:44px;margin:-22px 0 0 -22px;border-radius:50%;border:3px solid rgba(22,163,74,.85);z-index:2147483646;pointer-events:none;opacity:0;transition:transform 320ms ease-out, opacity 320ms ease-out';
    document.body.append(ring, cursor);
    const flash = document.createElement('div');
    flash.id = 'rec-flash';
    flash.style.cssText = 'position:fixed;left:0;top:0;width:24px;height:24px;background:#ff00ff;z-index:2147483647;display:none';
    document.body.append(flash);
    addEventListener('mousemove', (e) => {
      cursor.style.display = 'block';
      cursor.style.left = (e.clientX - 3) + 'px';
      cursor.style.top = (e.clientY - 2) + 'px';
    }, true);
    addEventListener('mousedown', (e) => {
      cursor.style.transform = 'scale(0.85)';
      ring.style.transition = 'none';
      ring.style.left = e.clientX + 'px';
      ring.style.top = e.clientY + 'px';
      ring.style.transform = 'scale(0.4)';
      ring.style.opacity = '1';
      requestAnimationFrame(() => requestAnimationFrame(() => {
        ring.style.transition = 'transform 320ms ease-out, opacity 320ms ease-out';
        ring.style.transform = 'scale(1)';
        ring.style.opacity = '0';
      }));
    }, true);
    addEventListener('mouseup', () => { cursor.style.transform = 'scale(1)'; }, true);
  };
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', install);
  else install();
})();
"""


class Take:
    """The clock and the pointer of one take."""

    def __init__(self, page: Page):
        self.page = page
        self.start = 0.0
        self.pointer = (1500.0, 900.0)
        self.clicks: list[float] = []

    def begin(self) -> float:
        """Flash the marker, then start the scene clock; returns the flash's wall time."""
        self.page.evaluate("document.getElementById('rec-flash').style.display = 'block'")
        flashed = time.monotonic()
        self.page.wait_for_timeout(FLASH_SECONDS * 1000)
        self.page.evaluate("document.getElementById('rec-flash').style.display = 'none'")
        self.start = flashed + FLASH_LEAD
        self.wait_until(0.0)
        return flashed

    def wait_until(self, seconds: float) -> None:
        remaining = self.start + seconds - time.monotonic()
        if remaining > 0:
            self.page.wait_for_timeout(remaining * 1000)

    def glide(self, target: tuple[float, float], seconds: float) -> None:
        """Move the pointer to `target` over `seconds` with an ease-in-out path, as a hand does."""
        (x0, y0), (x1, y1) = self.pointer, target
        begun = time.monotonic()
        while True:
            u = min((time.monotonic() - begun) / seconds, 1.0)
            eased = 0.5 - 0.5 * math.cos(math.pi * u)
            self.page.mouse.move(x0 + (x1 - x0) * eased, y0 + (y1 - y0) * eased)
            if u >= 1.0:
                break
            self.page.wait_for_timeout(1000 / 60)
        self.pointer = target

    def click(self) -> None:
        """Press and release; the press time (scene seconds) places the click sound."""
        self.clicks.append(round(time.monotonic() - self.start, 3))
        self.page.mouse.down()
        self.page.wait_for_timeout(90)
        self.page.mouse.up()

    def show_pointer(self) -> None:
        self.page.mouse.move(*self.pointer)

    def type(self, text: str, seconds: float) -> None:
        self.page.keyboard.type(text, delay=seconds * 1000 / len(text))


def center(page: Page, selector: str, dy: float = 0.0) -> tuple[float, float]:
    box = page.locator(selector).first.bounding_box()
    return (box["x"] + box["width"] / 2, box["y"] + box["height"] / 2 + dy)


def marker(page: Page, index: int) -> tuple[float, float]:
    """A point on the upper half of a marker pin, where it is not covered by its neighbours."""
    box = page.locator(".leaflet-marker-icon").nth(index).bounding_box()
    return (box["x"] + box["width"] / 2, box["y"] + box["height"] * 0.3)


def open_map(page: Page) -> None:
    page.goto(f"{APP}/")
    page.wait_for_selector(".leaflet-marker-icon")
    page.wait_for_load_state("networkidle")


def cluster(page: Page) -> tuple[float, float]:
    """The middle of the four pins' tips, where the wheel zoom keeps them in view."""
    boxes = [page.locator(".leaflet-marker-icon").nth(index).bounding_box() for index in range(4)]
    return (
        sum(box["x"] + box["width"] / 2 for box in boxes) / 4,
        sum(box["y"] + box["height"] for box in boxes) / 4,
    )


def zoom_in(page: Page) -> None:
    """Three wheel steps of 60 px, about one zoom level each: from 12 to 15, all four pins
    inside the 500 px map."""
    for _ in range(3):
        page.mouse.wheel(0, -60)
        page.wait_for_timeout(450)


def zoomed_map(page: Page, take: Take) -> None:
    """The map as s09 leaves it."""
    take.pointer = cluster(page)
    take.show_pointer()
    zoom_in(page)
    page.wait_for_load_state("networkidle")
    page.wait_for_timeout(600)


# Praça da República is point 1 and Estação das Docas point 4 in the API's order.
REPUBLICA = 0
DOCAS = 3


def s09(page: Page, take: Take) -> None:
    open_map(page)
    take.pointer = (1500.0, 880.0)
    take.begin()
    # "pontos marcados" (6.0 s into the clip): the pointer moves to the points and zooms in.
    take.wait_until(VOICE_START + 5.2)
    take.glide(cluster(page), 0.8)
    zoom_in(page)
    take.wait_until(8.9)


def s10(page: Page, take: Take) -> None:
    open_map(page)
    zoomed_map(page, take)
    take.begin()
    take.glide(marker(page, REPUBLICA), 0.9)
    take.wait_until(VOICE_START + 0.89)  # "República"
    take.click()
    page.wait_for_selector(".leaflet-popup a")
    take.glide(center(page, ".leaflet-popup a"), 0.45)
    take.wait_until(VOICE_START + 1.93)  # "detalhes"
    take.click()
    page.wait_for_url("**/ponto/1")
    page.wait_for_selector("text=Horários de Funcionamento")
    take.show_pointer()
    # "segunda, quarta e sexta": the pointer rests beside the hours line.
    take.wait_until(VOICE_START + 5.6)
    hours = center(page, "text=Horários de Funcionamento")
    take.glide((hours[0] + 330, hours[1] + 40), 0.8)
    take.wait_until(12.1)


def s11(page: Page, take: Take) -> None:
    page.goto(f"{APP}/ponto/1")
    page.wait_for_selector("text=Voltar para o Mapa")
    take.pointer = (1100.0, 720.0)
    take.show_pointer()
    take.begin()
    take.glide(center(page, "text=Voltar para o Mapa"), 0.35)
    take.wait_until(VOICE_START + 0.01)  # "Volto"
    take.click()
    page.wait_for_selector(".leaflet-marker-icon")
    page.wait_for_timeout(250)
    take.show_pointer()
    # Docas is the southernmost point, drawn on top of the others at this zoom.
    box = page.locator(".leaflet-marker-icon").nth(DOCAS).bounding_box()
    take.glide((box["x"] + box["width"] / 2, box["y"] + box["height"] * 0.75), 0.5)
    take.wait_until(VOICE_START + 1.30)  # "Estação"
    take.click()
    page.wait_for_selector(".leaflet-popup a")
    take.glide(center(page, ".leaflet-popup a"), 0.35)
    take.wait_until(VOICE_START + 1.92)  # "Docas"
    take.click()
    page.wait_for_url("**/ponto/4")
    page.wait_for_selector("text=Descrição")
    take.show_pointer()
    take.wait_until(VOICE_START + 4.0)
    description = center(page, "text=Descrição")
    take.glide((description[0] + 260, description[1] + 40), 0.6)
    take.wait_until(7.1)


def s12(page: Page, take: Take) -> None:
    # The tab opens on Legislação, which the video never shows (P5): switch off camera.
    page.goto(f"{APP}/dicas")
    page.get_by_text("Dicas de Reciclagem", exact=True).first.click()
    page.wait_for_timeout(400)
    take.pointer = (1500.0, 300.0)
    take.show_pointer()
    take.begin()
    # "tirar fita adesiva e grampo": the pointer stops beside the paper card's first tip.
    take.wait_until(VOICE_START + 4.9)
    box = page.get_by_text("Remova fitas adesivas e grampos").bounding_box()
    take.glide((box["x"] + 300, box["y"] + box["height"] / 2 + 18), 0.8)
    take.wait_until(9.4)


def s13(page: Page, take: Take) -> None:
    page.goto(f"{APP}/dicas")
    page.get_by_text("Dicas de Reciclagem", exact=True).first.click()
    page.wait_for_timeout(400)
    take.pointer = (1500.0, 300.0)
    take.show_pointer()
    take.begin()
    take.glide(center(page, 'h3:text-is("Descarte Correto")'), 0.5)
    take.wait_until(VOICE_START + 0.04)  # "Resíduos"
    take.click()
    page.wait_for_timeout(300)
    # "A tela diz onde entregar": the pointer moves down to the drop-off points.
    take.wait_until(VOICE_START + 5.5)
    box = page.get_by_text("Pontos de Entrega Voluntária").bounding_box()
    take.glide((box["x"] + 320, box["y"] + 60), 0.8)
    take.wait_until(8.8)


def s14(page: Page, take: Take, user: dict) -> None:
    page.goto(f"{APP}/register")
    page.wait_for_selector("text=Cadastrar")
    take.pointer = (1300.0, 700.0)
    take.show_pointer()
    take.begin()
    take.glide(center(page, "form input >> nth=0"), 0.3)
    take.click()
    take.type(user["username"], 0.45)
    take.glide(center(page, "form input >> nth=1"), 0.15)
    take.click()
    take.type(user["email"], 0.6)
    take.glide(center(page, "form input >> nth=2"), 0.15)
    take.click()
    take.type(user["password"], 0.3)
    take.glide(center(page, "button[type=submit]"), 0.2)
    take.wait_until(VOICE_START + 1.86)
    take.click()
    page.wait_for_selector("text=Cadastro realizado")
    take.glide(center(page, "header >> text=Login"), 0.4)
    take.wait_until(VOICE_START + 2.06)  # "entrar"
    take.click()
    page.wait_for_url("**/login")
    # The register form can still be mounted for a moment after the URL changes.
    page.wait_for_timeout(300)
    page.wait_for_selector("form input")
    take.show_pointer()
    take.glide(center(page, "form input >> nth=0"), 0.2)
    take.click()
    take.type(user["username"], 0.35)
    take.glide(center(page, "form input >> nth=1"), 0.15)
    take.click()
    take.type(user["password"], 0.25)
    take.glide(center(page, "button[type=submit]"), 0.2)
    take.click()
    page.wait_for_url(f"{APP}/")
    take.show_pointer()
    # "o login não libera nenhuma função extra": the pointer goes to the header, where only
    # "Sair" changed.
    take.wait_until(VOICE_START + 5.3)
    take.glide(center(page, "header >> text=Sair"), 0.7)
    take.wait_until(10.3)


def length_seconds(video: pathlib.Path) -> float:
    """The take's length: its frame count over the recording's 25 fps."""
    frames = subprocess.run(
        ["ffprobe", "-v", "error", "-count_packets", "-select_streams", "v", "-show_entries", "stream=nb_read_packets", "-of", "csv=p=0", str(video)],
        capture_output=True, check=True, text=True,
    ).stdout
    return int(frames) / 25


def flash_time(video: pathlib.Path) -> float:
    """Seconds into the video of the first frame showing the magenta marker."""
    raw = subprocess.run(
        ["ffmpeg", "-v", "error", "-i", str(video), "-vf", "crop=8:8:8:8,scale=1:1,fps=120", "-f", "rawvideo", "-pix_fmt", "rgb24", "-"],
        capture_output=True, check=True,
    ).stdout
    for index in range(0, len(raw) - 2, 3):
        r, g, b = raw[index], raw[index + 1], raw[index + 2]
        if r > 200 and g < 80 and b > 200:
            return index / 3 / 120
    raise RuntimeError(f"no marker in {video}")


SCENES = {
    "s09-demo-mapa": s09,
    "s10-demo-detalhe": s10,
    "s11-demo-tipo": s11,
    "s12-demo-dicas": s12,
    "s13-demo-descarte": s13,
    "s14-demo-conta": s14,
}

media_dir, record_dir = (pathlib.Path(p) for p in sys.argv[1:3])
only = set(sys.argv[3:]) or set(SCENES)
record_dir.mkdir(parents=True, exist_ok=True)
user = json.loads((pathlib.Path(__file__).parent / "usuario-teste.json").read_text())

with sync_playwright() as playwright:
    browser = playwright.chromium.launch()
    for scene, run in SCENES.items():
        if scene not in only:
            continue
        work = record_dir / "raw"
        context = browser.new_context(viewport=VIEWPORT, record_video_dir=str(work), record_video_size=VIEWPORT)
        context.add_init_script(CURSOR_SCRIPT)
        page = context.new_page()
        take = Take(page)
        if run is s14:
            run(page, take, user)
        else:
            run(page, take)
        video = pathlib.Path(page.video.path())
        context.close()
        target = media_dir / f"demo-{scene}.webm"
        video.replace(target)
        start = flash_time(target) + FLASH_LEAD
        length = length_seconds(target)
        record = {"scene": scene, "file": target.name, "start_seconds": round(start, 3), "length_seconds": length, "clicks": take.clicks}
        (record_dir / f"{scene}.json").write_text(json.dumps(record, indent=1) + "\n")
        print(f"{scene:20} start {start:6.3f} s, length {length:6.2f} s, clicks {take.clicks}")
    browser.close()
