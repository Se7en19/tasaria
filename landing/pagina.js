// Videos en bucle, entradas al bajar y menú. Sin este archivo la página se lee completa y los videos usan los controles del navegador.
const quieto = matchMedia('(prefers-reduced-motion: reduce)');

for (const figura of document.querySelectorAll('.video')) {
  const video = figura.querySelector('video'), boton = figura.querySelector('.pausa');
  let quiere = !quieto.matches; // lo que la persona eligió con el botón
  let visible = false, sostenido = false;

  const aplicar = () => {
    boton.classList.toggle('detenido', !quiere);
    boton.setAttribute('aria-label', `${quiere ? 'Pausar' : 'Reproducir'}: ${video.getAttribute('aria-label')}`);
    if (!quiere || !visible || sostenido) return video.pause();
    video.play().catch((e) => { if (e.name === 'NotAllowedError') { quiere = false; aplicar(); } });
  };

  video.controls = false;
  boton.hidden = false;
  boton.addEventListener('click', () => { quiere = !quiere; aplicar(); });
  quieto.addEventListener('change', () => { quiere = !quieto.matches; aplicar(); });

  // Se detiene mientras se mantiene presionado. Al deslizar para bajar, el navegador cancela y sigue.
  const soltar = () => { if (sostenido) { sostenido = false; aplicar(); } };
  video.addEventListener('pointerdown', (e) => {
    if (e.button !== 0) return;
    video.setPointerCapture(e.pointerId);
    sostenido = true;
    aplicar();
  });
  for (const fin of ['pointerup', 'pointercancel', 'lostpointercapture']) video.addEventListener(fin, soltar);
  video.addEventListener('contextmenu', (e) => { if (sostenido) e.preventDefault(); });

  new IntersectionObserver(([e]) => { visible = e.isIntersecting; aplicar(); }, { threshold: 0.2 }).observe(video);
  aplicar();
}

const entradas = new IntersectionObserver((vistas) => {
  for (const v of vistas) if (v.isIntersecting) { v.target.classList.add('dentro'); entradas.unobserve(v.target); }
}, { rootMargin: '0px 0px -12% 0px' });
for (const e of document.querySelectorAll('[data-entra]')) entradas.observe(e);

const menu = document.getElementById('menu');
menu.addEventListener('click', (e) => { if (e.target.closest('a')) menu.hidePopover(); });

// Tema: comparte la elección con la documentación. Si coincide con el sistema no se guarda y vuelve a seguirlo.
const raiz = document.documentElement;
const oscuro = matchMedia('(prefers-color-scheme: dark)');
const elegir = (tema) => {
  if (tema) raiz.dataset.theme = tema; else delete raiz.dataset.theme;
  // La barra del navegador en el celular sigue al tema elegido.
  document.querySelectorAll('meta[name="theme-color"]').forEach((m) => {
    m.content = (tema || (m.media.includes('dark') ? 'dark' : 'light')) === 'dark' ? '#0f1012' : '#f5f5f4';
  });
};
elegir(raiz.dataset.theme);
addEventListener('storage', (e) => { if (e.key === 'starlight-theme') elegir(e.newValue); });
document.querySelector('.tema').addEventListener('click', () => {
  const sistema = oscuro.matches ? 'dark' : 'light';
  const nuevo = (raiz.dataset.theme || sistema) === 'dark' ? 'light' : 'dark';
  elegir(nuevo === sistema ? '' : nuevo);
  try { localStorage.setItem('starlight-theme', nuevo === sistema ? '' : nuevo); } catch {}
});

// Descarga: solo la del sistema de quien visita. En otros sistemas, o sin JavaScript, se ven las dos.
const agente = navigator.userAgent;
const so = /Android|iPhone|iPad|CrOS/.test(agente) ? '' : /Windows/.test(agente) ? 'windows' : /Linux/.test(agente) ? 'linux' : '';
if (so) {
  const bloque = document.querySelector('.descargar'), otro = bloque.querySelector('.otro');
  const nombres = { linux: 'Linux', windows: 'Windows' };
  const mostrar = (cual) => {
    bloque.dataset.so = cual;
    otro.textContent = `¿Instalas en otro equipo? Ver la descarga para ${nombres[cual === 'linux' ? 'windows' : 'linux']}`;
  };
  otro.hidden = false;
  otro.addEventListener('click', () => mostrar(bloque.dataset.so === 'linux' ? 'windows' : 'linux'));
  mostrar(so);
}
