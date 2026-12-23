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
