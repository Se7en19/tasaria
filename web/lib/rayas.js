// Rayas de vidrio en diagonal, por pares: una fina y una gruesa, como el travesaño de la T de Tasaria.
// El lienzo es transparente: el fondo y el color salen de las variables del tema.
const vertice = 'attribute vec2 p;void main(){gl_Position=vec4(p,0.,1.);}';
const fragmento = `precision highp float;
uniform vec2 tam;uniform float t;uniform vec2 raton;uniform vec3 tinta;uniform float escala;
float azar(vec2 p){return fract(sin(dot(p,vec2(12.9898,78.233)))*43758.5453);}
void main(){
  vec2 p=(gl_FragCoord.xy-.5*tam)/escala;
  float u=.82*p.x+.572*p.y, v=-.572*p.x+.82*p.y;
  float par=floor(u/150.+.5), l=fract(u/150.+.5)*150.;
  float gruesa=smoothstep(0.,1.5,l-34.)*(1.-smoothstep(0.,1.5,l-144.));
  float fina=smoothstep(0.,1.5,l-10.)*(1.-smoothstep(0.,1.5,l-24.));
  float id=par*2.+step(30.,l);
  float vaiven=sin(t*.3+id*1.7)*34.+raton.x*22.*sin(id)+raton.y*26.;
  float medio=(azar(vec2(id,3.))-.5)*260.+vaiven;
  float largo=(330.+azar(vec2(id,7.))*170.)*(1.-.13*abs(par))-step(l,30.)*70.;
  float n=azar(gl_FragCoord.xy+floor(t*10.)*.013)-.5;
  float dentro=1.-smoothstep(largo-90.,largo+30.,abs(v-medio)+n*110.);
  float canto=exp(-abs(l-36.)*.35)+exp(-abs(l-142.)*.35);
  float luz=.76+.24*sin(v*.006+id*2.+t*.2)+canto*.16+n*.05;
  float a=dentro*max(gruesa,fina)*(1.-smoothstep(520.,760.,length(p*vec2(.8,1.1))));
  a*=clamp(luz,0.,1.); // la luz va en la opacidad: oscurece sobre negro y aclara sobre blanco
  gl_FragColor=vec4(tinta*a,a);
}`;

export function rayas(c) {
  const gl = c.getContext('webgl', { premultipliedAlpha: true, antialias: false });
  if (!gl) return; // sin WebGL queda el fondo plano
  // Sin tarjeta gráfica cada cuadro lo calcula el procesador: se pinta uno fijo.
  const motor = gl.getExtension('WEBGL_debug_renderer_info');
  const lento = /swiftshader|llvmpipe|basic render/i.test(gl.getParameter(motor ? motor.UNMASKED_RENDERER_WEBGL : gl.RENDERER));
  const prog = gl.createProgram();
  for (const [tipo, texto] of [[gl.VERTEX_SHADER, vertice], [gl.FRAGMENT_SHADER, fragmento]]) {
    const s = gl.createShader(tipo); gl.shaderSource(s, texto); gl.compileShader(s); gl.attachShader(prog, s);
  }
  gl.linkProgram(prog); gl.useProgram(prog);
  gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
  gl.enableVertexAttribArray(0); gl.bindAttribLocation(prog, 0, 'p'); gl.vertexAttribPointer(gl.getAttribLocation(prog, 'p'), 2, gl.FLOAT, false, 0, 0);
  const u = Object.fromEntries(['tam', 't', 'raton', 'tinta', 'escala'].map((k) => [k, gl.getUniformLocation(prog, k)]));

  const quieto = matchMedia('(prefers-reduced-motion: reduce)'), oscuro = matchMedia('(prefers-color-scheme: dark)');
  const fijo = () => lento || quieto.matches;
  let cuadro = 0, antes = 0, visible = true, x = 0, y = 0, mx = 0, my = 0;
  const pintar = (ms) => {
    cuadro = 0;
    // A 30 cuadros: el vaivén es lento y así ocupa la mitad del equipo.
    if (ms - antes < 32 && !fijo()) return seguir();
    antes = ms;
    x += (mx - x) * 0.09; y += (my - y) * 0.09;
    gl.uniform1f(u.t, fijo() ? 4 : ms / 1000 + 4); gl.uniform2f(u.raton, x, y);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
    seguir();
  };
  const seguir = (forzar) => { if (!cuadro && (forzar || (visible && !fijo()))) cuadro = requestAnimationFrame(pintar); };
  const medir = () => {
    const d = Math.min(devicePixelRatio, 1.5);
    c.width = c.clientWidth * d; c.height = c.clientHeight * d;
    gl.viewport(0, 0, c.width, c.height);
    gl.uniform2f(u.tam, c.width, c.height);
    gl.uniform1f(u.escala, d * Math.max(0.62, Math.min(1.25, c.clientWidth / 1300)));
    seguir(true);
  };
  const color = () => {
    const [r, g, b] = getComputedStyle(c).color.match(/[\d.]+/g).map(Number);
    gl.uniform3f(u.tinta, r / 255, g / 255, b / 255);
    seguir(true);
  };
  const mover = (e) => { mx = (e.clientX / innerWidth) * 2 - 1; my = 1 - (e.clientY / innerHeight) * 2; };
  const tam = new ResizeObserver(medir), vista = new IntersectionObserver(([e]) => { visible = e.isIntersecting; seguir(); });
  const tema = new MutationObserver(color);
  tam.observe(c); vista.observe(c); tema.observe(document.documentElement, { attributeFilter: ['data-theme'] });
  oscuro.addEventListener('change', color); quieto.addEventListener('change', color); addEventListener('pointermove', mover);
  color();
  return () => {
    cancelAnimationFrame(cuadro); tam.disconnect(); vista.disconnect(); tema.disconnect();
    oscuro.removeEventListener('change', color); quieto.removeEventListener('change', color); removeEventListener('pointermove', mover);
  };
}
