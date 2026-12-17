(function () {
  const LOGO = [
    "...###....###",
    "..####...####",
    "..####...####",
    "..####...###.",
    "..####..####.",
    "..##########.",
    ".##########..",
    ".###....###..",
    "####...####..",
    "####...####..",
    "###....###...",
  ];
  const ATLAS = { es: 0, pt: 1, it: 2, fr: 3, de: 4, en: 5 };
  const LISO = 6;
  const BARRO = 7;
  const POR_PIEZA = 12;
  const LETRA = 8;
  const POR_ESTILO = 128;
  const ESTILO = { normal: 0, cad: 1, num: 2, salida: 3, pal: 5, tip: 11 };
  const ESMALTES = ["#1c7048", "#1d43ac", "#0a5f6b", "#a93c1f", "#2b2b35", "#7d1d33"];
  const FONDOS = ["#e7eaed", "#f4c44f", "#f7dfe3", "#11142a", "#e7eaed", ...ESMALTES, ...ESMALTES.map(() => "#dfe6ea")];
  const TINTAS = ["#1b2140", "#4a2a04", "#8a1b52", "#f6f1de", "#1b2140", ...ESMALTES.map(() => "#fffdf2"), ...ESMALTES];
  const color = (lista) => new Float32Array(lista.flatMap((c) => [1, 3, 5].map((i) => parseInt(c.slice(i, i + 2), 16) / 255)));
  const RGB_FONDOS = color(FONDOS);
  const RGB_TINTAS = color(TINTAS);

  const RUIDO = `
    float azar(vec2 p){p=fract(p*vec2(123.34,456.21));p+=dot(p,p+45.32);return fract(p.x*p.y);}
    float ruido(vec2 p){vec2 i=floor(p),f=fract(p);f=f*f*(3.-2.*f);
      return mix(mix(azar(i),azar(i+vec2(1,0)),f.x),mix(azar(i+vec2(0,1)),azar(i+vec2(1,1)),f.x),f.y);}
    float rama(vec2 p,float giro,float sep,float paso,float largo,float blando,float s){
      p=mat2(cos(giro),-sin(giro),sin(giro),cos(giro))*p;
      float m=0.,fila=floor(p.y/sep);
      for(int k=0;k<2;k++){
        float f=fila+float(k)-step(fract(p.y/sep),.5);
        float h=azar(vec2(f,s));
        float x=p.x+h*900.;
        float y=p.y-(f+.5)*sep-sin(x/(190.+90.*h)+h*6.)*sep*.22-sin(uT*(.5+h*.3)+h*6.+x/420.)*5.;
        float hay=smoothstep(.30,.42,ruido(vec2(x/310.,f*3.7+s)));
        m=max(m,hay*(1.-smoothstep(.8,2.2+blando*4.,abs(y))));
        float c=floor(x/paso);
        for(int q=-4;q<=1;q++){
          float n=c+float(q),r=azar(vec2(n,f+s*7.));
          if(r<.12)continue;
          float lado=mod(n,2.)<.5?1.:-1.;
          float a=lado*(.55+.5*r)+sin(uT*(.8+r*.6)+n)*.07;
          vec2 d=vec2(x-(n+.5)*paso,y);
          d=mat2(cos(a),-sin(a),sin(a),cos(a))*d;
          float l=largo*(.7+.5*r);
          d.x-=l*.52;
          float u=clamp(d.x/l+.5,0.,1.);
          float ancho=l*.135*sqrt(max(u*(1.-u)*4.,0.))*(1.15-.4*u);
          float dist=max(abs(d.y)-ancho,abs(d.x)-l*.5);
          m=max(m,hay*(1.-smoothstep(-blando*l*.06,blando*l*.07,dist)));
        }
      }
      return m;}
    float sombra(vec2 p){
      vec2 v=vec2(sin(uT*.42)*8.+sin(uT*.19)*12.,cos(uT*.33)*5.);
      vec2 q=p+v;
      float diagonal=(p.x*.55-p.y)/uMundo.y;
      float copa=1.-smoothstep(-.35,.62,diagonal);
      copa*=smoothstep(.28,.60,ruido(q/260.+3.)+.12);
      float a=rama(q,.46,168.,31.,96.,.9,1.);
      float b=rama(q*.8+v+vec2(90.,40.),.86,210.,40.,118.,3.2,5.);
      float lejos=smoothstep(.45,.85,ruido(q/120.+vec2(uT*.03,9.)))*.35*(1.-smoothstep(-.1,1.1,diagonal));
      return clamp(max(max(a,b*.62)*copa,lejos),0.,1.);}`;

  const VERTICE = `#version 300 es
    layout(location=0) in vec3 aP;layout(location=1) in vec3 aN;layout(location=2) in vec2 aU;layout(location=3) in float aC;
    layout(location=4) in vec4 iA;layout(location=5) in vec4 iB;layout(location=6) in vec4 iD;
    uniform vec2 uMundo;uniform vec2 uCam;uniform float uLado;
    out vec3 vP;out vec3 vN;out vec2 vU;flat out float vT;flat out float vCara;flat out float vS;flat out vec2 vE;
    mat3 giro(float a,float eje){float c=cos(a),s=sin(a);
      return eje<.5?mat3(c,0,-s,0,1,0,s,0,c):mat3(1,0,0,0,c,s,0,-s,c);}
    void main(){
      mat3 g=giro(iA.z,iB.z);
      mat3 t=giro(iD.x,0.)*giro(iD.y,1.);
      vec3 p=t*(g*(aP*vec3(uLado,uLado,uLado*.16)));
      p+=vec3(iA.xy,iA.w);
      vP=p;vN=t*(g*aN);vCara=aC;vS=iB.w;vE=iD.zw;
      vU=aU;
      if(aC>.5&&aC<1.5){if(iB.z<.5)vU.x=1.-vU.x;else vU.y=1.-vU.y;}
      vT=aC<.5?iB.x:iB.y;
      float d=1500.;
      vec2 q=(p.xy-uCam*p.z*.0)*d/(d-p.z);
      gl_Position=vec4(q*2./uMundo,-p.z/900.,1.);
    }`;

  const FRAGMENTO = `#version 300 es
    precision highp float;
    in vec3 vP;in vec3 vN;in vec2 vU;flat in float vT;flat in float vCara;flat in float vS;flat in vec2 vE;
    uniform sampler2D uTex;uniform sampler2D uLetras;uniform vec3 uFondos[17];uniform vec3 uTintas[17];uniform vec2 uMundo;uniform vec2 uCam;uniform float uT;out vec4 color;
    ${RUIDO}
    void main(){
      vec3 barro=mix(vec3(.72,.36,.22),vec3(.82,.46,.29),ruido(vP.xy*.12+vS*40.));
      vec3 N=normalize(vN);vec3 base;float brillo=0.;
      if(vCara>1.5){base=barro*.92;}
      else{
        vec2 u=vU;vec2 e=min(u,1.-u);
        vec2 bisel=(1.-smoothstep(0.,.055,e))*sign(u-.5);
        vec2 onda=vec2(sin(u.y*5.+vS*40.)+.6*sin(u.x*7.+u.y*3.+vS*17.),sin(u.x*4.6+vS*29.)+.6*sin(u.y*6.4-u.x*2.+vS*71.));
        float lado=vCara<.5?1.:-1.;
        vec3 suma=vec3((bisel.x*.55+onda.x*.012)*lado,-bisel.y*.55+onda.y*.012,0.);
        if(vT>7.5){
          float n=floor(vT-7.5);float g=mod(n,128.);int e=int(floor(n/128.)+.5);
          vec2 celda=vec2(mod(g,16.),floor(g/16.));vec2 rejilla=vec2(16.,8.);
          float m=textureGrad(uLetras,(celda+clamp(u,.01,.99))/rejilla,dFdx(vU)/rejilla*.8,dFdy(vU)/rejilla*.8).r;
          base=pow(mix(uFondos[e],uTintas[e],smoothstep(.12,.78,m)),vec3(2.2));
          base*=.95+.08*fract(vS*7.3);
          base=mix(base,base*vec3(.93,.95,1.),ruido(u*2.+vS*9.)*.4);
          brillo=.8;
        }else if(vT<6.5){
          vec2 w=u;if(vT>3.5&&vT<4.5){if(vE.x>.5)w.x=1.-w.x;if(vE.y>.5)w.y=1.-w.y;}
          if(vT<5.5){
            w=clamp(w,.004,.996);
            vec2 at=vec2((floor(vT+.5)+w.x)/6.,w.y);
            vec2 gx=dFdx(vU)*vec2(1./6.,1.),gy=dFdy(vU)*vec2(1./6.,1.);
            base=textureGrad(uTex,at,gx*.8,gy*.8).rgb;
          }else base=vec3(.905,.918,.930);
          base=pow(base,vec3(2.2));
          base*=.95+.08*fract(vS*7.3);
          base=mix(base,base*vec3(.93,.95,1.),ruido(u*2.+vS*9.)*.5);
          brillo=1.;
        }else{base=pow(barro,vec3(2.2))*1.15;suma*=.5;}
        N=normalize(N+suma+vec3((fract(vS*13.7)-.5)*.05,(fract(vS*31.1)-.5)*.05,0.));
        base*=.80+.20*smoothstep(0.,.05,min(e.x,e.y));
      }
      if(vCara>1.5)base=pow(base,vec3(2.2));
      vec3 V=normalize(vec3(uCam*260.,1500.)-vec3(vP.xy*.75,vP.z));
      vec3 L=normalize(vec3(-.52,.60,.78));
      float s=1.-sombra(vP.xy+vP.z*vec2(.8,-.8));
      float dif=max(dot(N,L),0.);
      vec3 c=base*(vec3(.40,.47,.62)*(.74+.26*N.y)+vec3(1.10,.98,.80)*dif*mix(.10,1.,s)*.92);
      if(brillo>0.){
        vec3 R=reflect(-V,N);
        float sol=pow(max(dot(R,L),0.),90.)*s*1.5;
        vec2 r=R.xy/max(R.z,.2)+uCam*vec2(.10,.06);
        float hueco=smoothstep(.10,.14,r.x)*smoothstep(.34,.30,r.x)*smoothstep(.02,.06,r.y)*smoothstep(.42,.36,r.y);
        float f=.04+.96*pow(1.-max(dot(N,V),0.),5.);
        c+=brillo*sol*vec3(1.,.96,.88)+brillo*hueco*vec3(.15,.17,.20)+f*vec3(.5,.6,.75)*.5;
      }
      color=vec4(pow(c,vec3(1./2.2)),1.);
    }`;

  const V_FONDO = `#version 300 es
    layout(location=0) in vec2 aP;uniform vec2 uMundo;out vec2 vP;
    void main(){vP=aP*uMundo*.5;gl_Position=vec4(aP,.6,1.);}`;

  const F_FONDO = `#version 300 es
    precision highp float;in vec2 vP;uniform vec2 uMundo;uniform vec2 uCam;uniform float uT;uniform vec4 uPanel;uniform vec3 uCal;out vec4 color;
    ${RUIDO}
    void main(){
      vec2 p=vP;float s=1.-sombra(p);
      bool junta=p.x>uPanel.x&&p.x<uPanel.z&&p.y>uPanel.y&&p.y<uPanel.w;
      vec3 c;
      if(junta){
        float g=ruido(p*.5)*.12;
        c=pow(vec3(.60,.57,.53)-g,vec3(2.2))*(vec3(.45,.5,.6)+vec3(.55,.5,.42)*s);
      }else{
        float h=ruido(p/46.)*.6+ruido(p/13.)*.28+ruido(p/3.2)*.12;
        float hx=ruido((p+vec2(2.,0.))/46.)*.6+ruido((p+vec2(2.,0.))/13.)*.28+ruido((p+vec2(2.,0.))/3.2)*.12;
        float hy=ruido((p+vec2(0.,2.))/46.)*.6+ruido((p+vec2(0.,2.))/13.)*.28+ruido((p+vec2(0.,2.))/3.2)*.12;
        vec3 N=normalize(vec3((h-hx)*.55,(h-hy)*.55,1.));
        float d=max(dot(N,normalize(vec3(-.52,.60,.78))),0.);
        c=pow(uCal,vec3(2.2))*(vec3(.44,.50,.62)+vec3(.86,.76,.60)*d*mix(.26,1.,s));
        vec2 o=max(vec2(uPanel.x-p.x,0.),max(vec2(p.x-uPanel.z,uPanel.y-p.y),vec2(0.,p.y-uPanel.w)));
        float borde=length(max(o,0.));
        c*=1.-.30*exp(-borde*.16);
      }
      color=vec4(pow(c,vec3(1./2.2)),1.);
    }`;

  function programa(gl, v, f) {
    const p = gl.createProgram();
    for (const [t, s] of [[gl.VERTEX_SHADER, v], [gl.FRAGMENT_SHADER, f]]) {
      const sh = gl.createShader(t);
      gl.shaderSource(sh, s);
      gl.compileShader(sh);
      if (!gl.getShaderParameter(sh, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(sh));
      gl.attachShader(p, sh);
    }
    gl.linkProgram(p);
    const u = {};
    for (let i = 0; i < gl.getProgramParameter(p, gl.ACTIVE_UNIFORMS); i++) {
      const n = gl.getActiveUniform(p, i).name;
      u[n] = gl.getUniformLocation(p, n);
    }
    return { p, u };
  }

  function caja() {
    const d = [];
    const cara = (pts, n, c) => {
      const uv = [[0, 0], [1, 0], [1, 1], [0, 1]];
      for (const i of [0, 1, 2, 0, 2, 3]) d.push(...pts[i], ...n, uv[i][0], 1 - uv[i][1], c);
    };
    const a = 0.483;
    const m = a * 0.985;
    const g = [[-m, -m, 0.5], [m, -m, 0.5], [m, m, 0.5], [-m, m, 0.5]];
    const h = g.map(([x, y]) => [x, y, -0.5]);
    cara(g, [0, 0, 1], 0);
    cara(h, [0, 0, -1], 1);
    for (let i = 0; i < 4; i++) {
      const j = (i + 1) % 4;
      const n = [[0, -1, 0], [1, 0, 0], [0, 1, 0], [-1, 0, 0]][i];
      cara([h[i], h[j], g[j], g[i]], n, 2);
    }
    return new Float32Array(d);
  }

  const suave = (t) => (t < 0.5 ? 4 * t * t * t : 1 - Math.pow(-2 * t + 2, 3) / 2);

  class Muro {
    constructor(lienzo, opciones) {
      this.lienzo = lienzo;
      this.op = Object.assign({ idioma: "es", quieto: false, cal: [0.955, 0.945, 0.92], dibujo: "logo" }, opciones);
      const gl = (this.gl = lienzo.getContext("webgl2", { antialias: true, alpha: false, powerPreference: "high-performance" }));
      if (!gl) throw new Error("sin WebGL2");
      this.piezas = [];
      this.cam = [0, 0];
      this.camFin = [0, 0];
      this.idioma = this.op.idioma;
      this.visible = true;
      this.inicio = performance.now();
      this.tejas = programa(gl, VERTICE, FRAGMENTO);
      this.fondo = programa(gl, V_FONDO, F_FONDO);
      this.montar();
      if (this.op.dibujo === "codigo") this.alfabeto();
      this.fase = this.op.dibujo === "codigo" && !this.op.quieto ? "logo" : this.op.dibujo;
      this.textura();
      this.medir();
      new ResizeObserver(() => this.medir()).observe(lienzo);
      new IntersectionObserver((e) => {
        this.visible = e[0].isIntersecting;
        if (this.visible) this.pedir();
      }).observe(lienzo);
    }

    montar() {
      const gl = this.gl;
      this.vao = gl.createVertexArray();
      gl.bindVertexArray(this.vao);
      const b = gl.createBuffer();
      gl.bindBuffer(gl.ARRAY_BUFFER, b);
      gl.bufferData(gl.ARRAY_BUFFER, caja(), gl.STATIC_DRAW);
      let o = 0;
      [3, 3, 2, 1].forEach((n, i) => {
        gl.enableVertexAttribArray(i);
        gl.vertexAttribPointer(i, n, gl.FLOAT, false, 36, o * 4);
        o += n;
      });
      this.datosGl = gl.createBuffer();
      gl.bindBuffer(gl.ARRAY_BUFFER, this.datosGl);
      for (let i = 0; i < 3; i++) {
        gl.enableVertexAttribArray(4 + i);
        gl.vertexAttribPointer(4 + i, 4, gl.FLOAT, false, POR_PIEZA * 4, i * 16);
        gl.vertexAttribDivisor(4 + i, 1);
      }
      this.vaoFondo = gl.createVertexArray();
      gl.bindVertexArray(this.vaoFondo);
      const f = gl.createBuffer();
      gl.bindBuffer(gl.ARRAY_BUFFER, f);
      gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
      gl.enableVertexAttribArray(0);
      gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
    }

    alfabeto() {
      this.programas = {};
      const letras = new Set();
      for (const i of Object.keys(ATLAS)) {
        const p = (this.programas[i] = this.op.programa(i));
        for (const l of [...p.codigo.flat().map((f) => f.ch), ...p.salida.join("")]) letras.add(l);
      }
      letras.delete(" ");
      this.letras = new Map([[" ", 0], ...[...letras].map((l, i) => [l, i + 1])]);
      const lado = 128;
      const c = Object.assign(document.createElement("canvas"), { width: lado * 16, height: lado * 8 });
      const x = c.getContext("2d");
      x.fillStyle = "#000";
      x.fillRect(0, 0, c.width, c.height);
      x.fillStyle = "#fff";
      x.font = `700 104px "Atkinson Hyperlegible Mono", ui-monospace, monospace`;
      x.textAlign = "center";
      x.textBaseline = "alphabetic";
      for (const [l, i] of this.letras) x.fillText(l, ((i % 16) + 0.5) * lado, Math.floor(i / 16) * lado + 97);
      const gl = this.gl;
      this.textLetras = gl.createTexture();
      gl.bindTexture(gl.TEXTURE_2D, this.textLetras);
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, c);
      gl.generateMipmap(gl.TEXTURE_2D);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
      gl.texParameterf(gl.TEXTURE_2D, gl.TEXTURE_MAX_LEVEL, 4);
    }

    letra(ch, estilo, idioma) {
      const suyo = estilo === ESTILO.pal || estilo === ESTILO.tip ? ATLAS[idioma] : 0;
      return LETRA + (this.letras.get(ch) ?? 0) + POR_ESTILO * (estilo + suyo);
    }

    plano(alto) {
      const { codigo, salida } = this.programas.es;
      const vistas = Math.max(codigo.length + 2, Math.floor(alto / this.lado + 0.1));
      const conSalida = vistas >= codigo.length + salida.length + 4;
      const usadas = codigo.length + (conSalida ? salida.length + 1 : 0);
      const friso = Math.max(1, Math.min(3, Math.floor((vistas - usadas - 1) / 2)));
      const hueco = vistas - usadas - friso * 2;
      const arriba = friso + Math.max(0, Math.ceil(hueco / 2));
      return { friso, arriba, salida: conSalida ? arriba + codigo.length + 1 : -1, abajo: vistas - friso };
    }

    textura() {
      const gl = this.gl;
      const img = new Image();
      img.onload = () => {
        const t = (this.textura6 = gl.createTexture());
        gl.bindTexture(gl.TEXTURE_2D, t);
        gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, img);
        gl.generateMipmap(gl.TEXTURE_2D);
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
        gl.texParameterf(gl.TEXTURE_2D, gl.TEXTURE_MAX_LEVEL, 5);
        const ext = gl.getExtension("EXT_texture_filter_anisotropic");
        if (ext) gl.texParameterf(gl.TEXTURE_2D, ext.TEXTURE_MAX_ANISOTROPY_EXT, 8);
        this.lista = true;
        this.inicio = performance.now();
        this.estrenar();
        this.lienzo.dataset.listo = "";
        this.pedir();
      };
      img.src = window.ATLAS;
    }

    medir() {
      const w = this.lienzo.clientWidth;
      const h = this.lienzo.clientHeight;
      if (!w || !h) return;
      const dpr = Math.min(window.devicePixelRatio || 1, w < 800 ? 2 : 1.6);
      this.lienzo.width = Math.round(w * dpr);
      this.lienzo.height = Math.round(h * dpr);
      const clave = `${w}x${h}`;
      if (clave === this.clave) return;
      this.clave = clave;
      this.w = w;
      this.h = h;
      const r = this.op.panel(w, h);
      this.lado = r.ancho / r.columnas;
      const filas = Math.ceil(r.alto / this.lado - 0.02);
      const x0 = r.x - w / 2;
      const y0 = h / 2 - r.y;
      this.panel = [x0, y0 - filas * this.lado, x0 + r.columnas * this.lado, y0];
      if (this.op.dibujo === "codigo") this.traza = this.plano(r.alto);
      const viejas = this.piezas;
      this.piezas = [];
      const margenX = Math.round((r.columnas - LOGO[0].length) / 2);
      const margenY = r.fila ?? Math.max(1, Math.round((r.alto / this.lado - LOGO.length) / 2));
      for (let f = 0; f < filas; f++) {
        for (let c = 0; c < r.columnas; c++) {
          const enLogo = LOGO[f - margenY]?.[c - margenX] === "#";
          this.piezas.push({
            x: x0 + (c + 0.5) * this.lado,
            y: y0 - (f + 0.5) * this.lado,
            c, f, enLogo,
            s: Math.random(),
            frente: BARRO, dorso: BARRO, ang: 0, eje: 0, t0: -1, dur: 900,
            rx: 0, ry: 0, z: 0, visita: 0,
          });
        }
      }
      if (this.lista) {
        for (const p of this.piezas) p.frente = this.destino(p);
      }
      this.buf = new Float32Array(this.piezas.length * POR_PIEZA);
      this.columnas = r.columnas;
      this.filas = filas;
      if (viejas.length || this.lista) this.pedir();
    }

    destino(p, idioma = this.idioma) {
      if (this.fase !== "codigo") return p.enLogo ? ATLAS[idioma] : LISO;
      const t = this.traza;
      const { codigo, salida } = this.programas[idioma];
      if (p.f < t.friso || p.f >= t.abajo) return ATLAS[idioma];
      const l = codigo[p.f - t.arriba]?.[p.c - 1];
      if (l) return l.ch === " " ? LISO : this.letra(l.ch, l.e, idioma);
      const s = t.salida < 0 ? null : salida[p.f - t.salida];
      if (s !== null && s !== undefined) return this.letra([...s][p.c - 1] ?? " ", ESTILO.salida, idioma);
      return LISO;
    }

    voltear(p, tex, t0, dur, eje) {
      if (p.t0 >= 0) p.frente = p.dorso;
      p.dorso = tex;
      p.t0 = t0;
      p.dur = dur;
      p.eje = eje;
    }

    escribir() {
      this.fase = "codigo";
      const ahora = performance.now();
      const t = this.traza;
      for (const p of this.piezas) {
        const tex = this.destino(p);
        if ((p.t0 >= 0 ? p.dorso : p.frente) === tex) continue;
        const linea = t.salida >= 0 && p.f >= t.salida && p.f < t.abajo ? 1500 + (p.f - t.salida) * 420 : 0;
        this.voltear(p, tex, ahora + (linea ? linea + p.c * 22 : (p.f * 2.2 + p.c) * 26) + p.s * 60, 760, linea ? 1 : 0);
      }
      this.pedir();
    }

    estrenar() {
      const ahora = performance.now();
      if (this.fase === "logo" && this.op.dibujo === "codigo") setTimeout(() => this.escribir(), 2900);
      for (const p of this.piezas) {
        if (this.op.quieto) p.frente = this.destino(p);
        else this.voltear(p, this.destino(p), ahora + 250 + (p.c * 0.7 + p.f) * 46 + p.s * 130, 900, (p.c + p.f) % 2);
      }
    }

    cambiar(idioma, origen) {
      if (idioma === this.idioma) return;
      this.idioma = idioma;
      const ahora = performance.now();
      const ox = origen ? origen[0] : this.panel[0];
      const oy = origen ? origen[1] : this.panel[3];
      for (const p of this.piezas) {
        const tex = this.destino(p);
        const ahoraMismo = p.t0 >= 0 ? p.dorso : p.frente;
        if (ahoraMismo === tex) continue;
        if (this.op.quieto) p.frente = tex;
        else this.voltear(p, tex, ahora + Math.hypot(p.x - ox, p.y - oy) * 0.85 + p.s * 90, 820, p.eje ? 0 : 1);
      }
      this.pedir();
    }

    puntero(x, y) {
      const mx = x - this.w / 2;
      const my = this.h / 2 - y;
      this.camFin = [(mx / this.w) * 2, (my / this.h) * 2];
      this.raton = [mx, my];
      const ahora = performance.now();
      const p = this.piezas.find((q) => Math.abs(q.x - mx) < this.lado / 2 && Math.abs(q.y - my) < this.lado / 2);
      if (p && p !== this.ultima && !this.op.quieto && this.lista && p.t0 < 0) {
        const opciones = [0, 1, 2, 3, 4, 5].filter((n) => n !== p.frente);
        this.voltear(p, opciones[Math.floor(Math.random() * opciones.length)], ahora, 620, Math.abs(mx - (this.rx ?? mx)) > Math.abs(my - (this.ry ?? my)) ? 0 : 1);
        p.visita = ahora + 2600 + p.s * 900;
      }
      this.ultima = p;
      this.rx = mx;
      this.ry = my;
      this.pedir();
    }

    salir() {
      this.raton = null;
      this.ultima = null;
      this.camFin = [0, 0];
    }

    pedir() {
      if (this.cuadro || !this.lista) return;
      this.cuadro = requestAnimationFrame((t) => this.pintar(t));
    }

    pintar(t) {
      this.cuadro = 0;
      const gl = this.gl;
      const q = this.op.quieto;
      for (let i = 0; i < 2; i++) this.cam[i] += (this.camFin[i] - this.cam[i]) * 0.06;
      const L = this.lado;
      this.piezas.forEach((p, i) => {
        let ang = 0;
        let z = 0;
        if (p.t0 >= 0 && t >= p.t0) {
          const k = Math.min(1, (t - p.t0) / p.dur);
          ang = suave(k) * Math.PI;
          z = Math.sin(k * Math.PI) * L * 0.75;
          if (k >= 1) {
            p.frente = p.dorso;
            p.t0 = -1;
            ang = 0;
            z = 0;
          }
        }
        if (p.visita && t > p.visita && p.t0 < 0) {
          p.visita = 0;
          const d = this.destino(p);
          if (d !== p.frente) this.voltear(p, d, t, 760, p.eje ? 0 : 1);
        }
        let rx = 0;
        let ry = 0;
        let alza = 0;
        if (this.raton && !q) {
          const dx = p.x - this.raton[0];
          const dy = p.y - this.raton[1];
          const d = Math.hypot(dx, dy) / (L * 2.6);
          if (d < 1) {
            const f = (1 - d) * (1 - d);
            rx = (dx / L) * 0.16 * f;
            ry = (-dy / L) * 0.16 * f;
            alza = f * L * 0.18;
          }
        }
        p.rx += (rx - p.rx) * 0.14;
        p.ry += (ry - p.ry) * 0.14;
        p.z += (alza - p.z) * 0.14;
        this.buf.set(
          [p.x, p.y, ang, z + p.z - L * 0.08, p.frente, p.dorso, p.eje, p.s, p.rx, p.ry, p.c % 2 ? 0 : 1, p.f % 2 ? 0 : 1],
          i * POR_PIEZA,
        );
      });
      const seg = q ? 2 : (t - this.inicio) / 1000;
      gl.viewport(0, 0, this.lienzo.width, this.lienzo.height);
      gl.clear(gl.DEPTH_BUFFER_BIT);
      gl.enable(gl.DEPTH_TEST);
      gl.useProgram(this.fondo.p);
      gl.uniform2f(this.fondo.u.uMundo, this.w, this.h);
      gl.uniform1f(this.fondo.u.uT, seg);
      gl.uniform4f(this.fondo.u.uPanel, ...this.panel);
      gl.uniform3f(this.fondo.u.uCal, ...this.op.cal);
      gl.bindVertexArray(this.vaoFondo);
      gl.drawArrays(gl.TRIANGLES, 0, 3);
      gl.useProgram(this.tejas.p);
      gl.uniform2f(this.tejas.u.uMundo, this.w, this.h);
      gl.uniform2f(this.tejas.u.uCam, this.cam[0], this.cam[1]);
      gl.uniform1f(this.tejas.u.uT, seg);
      gl.uniform1f(this.tejas.u.uLado, L);
      gl.activeTexture(gl.TEXTURE0);
      gl.bindTexture(gl.TEXTURE_2D, this.textura6);
      gl.uniform1i(this.tejas.u.uTex, 0);
      if (this.textLetras) {
        gl.activeTexture(gl.TEXTURE1);
        gl.bindTexture(gl.TEXTURE_2D, this.textLetras);
        gl.uniform1i(this.tejas.u.uLetras, 1);
        gl.uniform3fv(this.tejas.u["uFondos[0]"], RGB_FONDOS);
        gl.uniform3fv(this.tejas.u["uTintas[0]"], RGB_TINTAS);
        gl.activeTexture(gl.TEXTURE0);
      }
      gl.bindVertexArray(this.vao);
      gl.bindBuffer(gl.ARRAY_BUFFER, this.datosGl);
      gl.bufferData(gl.ARRAY_BUFFER, this.buf, gl.DYNAMIC_DRAW);
      gl.drawArraysInstanced(gl.TRIANGLES, 0, 36, this.piezas.length);
      if (this.visible && !q) this.pedir();
    }
  }

  Muro.ESTILO = ESTILO;
  window.Muro = Muro;
})();
