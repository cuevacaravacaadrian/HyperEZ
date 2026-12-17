(function () {
  const $ = (s, d = document) => d.querySelector(s);
  const $$ = (s, d = document) => [...d.querySelectorAll(s)];
  const T = window.Traductor;
  const I = T.preparar(window.IDIOMAS);
  const raiz = document.documentElement;
  const base = document.body.dataset.raiz;
  const quieto = raiz.classList.contains("quieto");
  const datosPortada = $("#datos-portada") ? JSON.parse($("#datos-portada").textContent) : null;
  const X = JSON.parse($("#textos").textContent);
  const oyentes = [];
  let idioma = I[raiz.dataset.idioma] ? raiz.dataset.idioma : "es";
  raiz.dataset.idioma = idioma;

  const marcar = (grupo, activo) => grupo.forEach((b) => b.setAttribute("aria-pressed", String(b === activo)));
  const pintar = (lista, c) => T.pintar(lista, I, c);

  function poner(nuevo, { recordar = true, origen } = {}) {
    if (!I[nuevo]) return;
    const antes = idioma;
    idioma = nuevo;
    raiz.dataset.idioma = nuevo;
    $$("[data-pon]").forEach((b) => b.setAttribute("aria-pressed", String(b.dataset.pon === nuevo)));
    if (recordar) {
      try {
        localStorage.setItem("hez-idioma", nuevo);
      } catch {}
    }
    if (antes !== nuevo) oyentes.forEach((f) => f(nuevo, origen));
  }

  $$("[data-pon]").forEach((b) =>
    b.addEventListener("click", (e) => {
      pararCiclo();
      poner(b.dataset.pon, { origen: e.clientX ? [e.clientX, e.clientY] : null });
    }),
  );

  let ciclo = 0;
  const pausa = $(".pausa");
  function pararCiclo() {
    clearInterval(ciclo);
    ciclo = 0;
    if (pausa) pausa.hidden = true;
  }

  const mueve = $(".mueve");
  if (mueve) {
    $("span", mueve).textContent = quieto ? X.activar : X.quitar;
    mueve.addEventListener("click", () => {
      try {
        localStorage.setItem("hez-movimiento", quieto ? "si" : "no");
      } catch {}
      location.reload();
    });
  }

  const menu = $("#menu");
  const abreMenu = $(".abre-menu");
  abreMenu.addEventListener("click", () => {
    abreMenu.setAttribute("aria-expanded", String(menu.classList.toggle("abierto")));
  });

  const montarMuro = (lienzo) => {
    const zona = lienzo.parentElement;
    const corta = zona.classList.contains("corta");
    const conCodigo = !corta && datosPortada;
    const columnas = conCodigo ? 20 : 15;
    const programa = (i) => {
      const lista = T.traducir(I, datosPortada.muro.c, i);
      const lineas = [[]];
      lista.forEach((f, n) => {
        const c = T.clase(f, lista[n + 1], I, i);
        const e = window.Muro.ESTILO[{ dir: "pal", fun: "tip", car: "cad" }[c] ?? c] ?? 0;
        for (const ch of f.texto) ch === "\n" ? lineas.push([]) : lineas.at(-1).push({ ch, e });
      });
      return { codigo: lineas, salida: datosPortada.muro.s.split("\n") };
    };
    let muro;
    try {
      muro = new window.Muro(lienzo, {
        idioma,
        quieto,
        dibujo: conCodigo ? "codigo" : "logo",
        programa,
        panel: (w, h) => {
          if (w <= 800) return { x: 0, y: 0, ancho: w, alto: (w / columnas) * (conCodigo ? 12 : 13), columnas, fila: conCodigo ? undefined : 1 };
          const ancho = Math.round(w * (corta ? 0.5 : 0.56));
          return { x: w - ancho, y: 0, ancho, alto: h, columnas };
        },
      });
    } catch {
      zona.classList.add("sin-gl");
      return;
    }
    const lugar = (e) => {
      const r = lienzo.getBoundingClientRect();
      return [e.clientX - r.left, e.clientY - r.top];
    };
    zona.addEventListener("pointermove", (e) => e.pointerType !== "touch" && muro.puntero(...lugar(e)), { passive: true });
    zona.addEventListener("pointerdown", (e) => e.pointerType === "touch" && e.target === lienzo && muro.puntero(...lugar(e)));
    zona.addEventListener("pointerleave", () => muro.salir());
    oyentes.push((nuevo, origen) => {
      const r = lienzo.getBoundingClientRect();
      const o = origen ? [origen[0] - r.left - r.width / 2, r.height / 2 - (origen[1] - r.top)] : null;
      muro.cambiar(nuevo, o);
    });
  };
  const letrasListas = document.fonts ? Promise.race([document.fonts.load('700 104px "Atkinson Hyperlegible Mono"', "aé¡"), new Promise((r) => setTimeout(r, 1500))]) : Promise.resolve();
  letrasListas.catch(() => {}).then(() => $$(".muro").forEach(montarMuro));

  const titular = $(".titular");
  if (titular && datosPortada) {
    const h1 = titular.closest("h1");
    const dibujar = (c, animado) => {
      h1.setAttribute("aria-label", datosPortada.titulares[raiz.lang]);
      titular.setAttribute("aria-hidden", "true");
      titular.lang = c;
      titular.innerHTML = datosPortada.titulares[c]
        .split(" ")
        .map((p, i) => `<span${animado ? ` class="entra" style="animation-delay:${i * 90}ms"` : ""}>${p}</span>`)
        .join(" ");
    };
    dibujar(idioma, false);
    oyentes.push((c) => dibujar(c, !quieto));
    let guardado = null;
    try {
      guardado = localStorage.getItem("hez-idioma");
    } catch {}
    if (quieto || guardado) pausa.hidden = true;
    else {
      const orden = Object.keys(datosPortada.titulares);
      let visible = true;
      new IntersectionObserver((e) => (visible = e[0].isIntersecting)).observe(titular);
      ciclo = setInterval(() => {
        if (visible && !document.hidden) poner(orden[(orden.indexOf(idioma) + 1) % orden.length], { recordar: false });
      }, 9000);
      pausa.addEventListener("click", pararCiclo);
    }
  }

  const leer = $(".leer");
  if (leer) {
    const ofrecer = (c) => {
      const otro = c !== raiz.lang && datosPortada.leer[c];
      leer.hidden = !otro;
      if (!otro) return;
      [leer.textContent, leer.href] = [otro[0], base + otro[1]];
      leer.lang = leer.hreflang = c;
    };
    const suyo = (navigator.languages ?? [navigator.language]).map((l) => l.slice(0, 2)).find((l) => datosPortada.leer[l]);
    ofrecer(idioma !== raiz.lang ? idioma : (suyo ?? raiz.lang));
    $$("[data-pon]").forEach((b) => b.addEventListener("click", () => ofrecer(b.dataset.pon)));
  }

  const voces = $$(".voz li");
  const senalar = (k) => {
    $(".coro").classList.toggle("eligiendo", Boolean(k));
    voces.forEach((v) => v.classList.toggle("aqui", v.dataset.k === k));
  };
  voces.forEach((v) => {
    v.addEventListener("pointerenter", () => senalar(v.dataset.k));
    v.addEventListener("click", () => senalar(v.dataset.k));
  });
  $(".coro")?.addEventListener("pointerleave", (e) => e.pointerType !== "touch" && senalar(null));

  const editor = $(".editor");
  if (editor) {
    const area = $("textarea", editor);
    const codigo = $("code", editor);
    const viva = $(".viva");
    const baja = $(".baja");
    let programa = "planetas";
    let tocado = false;
    const texto = (l) => l.map((f) => f.texto).join("");

    const revisar = () => {
      $("pre", viva).textContent = tocado
        ? X.tocado
        : datosPortada.prog[programa].s;
      baja.hidden = !tocado;
    };
    const idiomaDe = (t) => /^\s*#([a-z]{2})\b/.exec(t)?.[1] ?? "en";
    const escribir = (lista, anteriores) => {
      const t = texto(lista);
      area.value = t;
      if (!anteriores || quieto) {
        codigo.innerHTML = `${pintar(lista, idiomaDe(t))}\n`;
        return;
      }
      let n = 0;
      codigo.innerHTML = `${lista
        .map((f, i) => {
          const clase = T.clase(f, lista[i + 1], I, idiomaDe(t));
          const marca = clase === "esp" ? "" : clase;
          const cambia = anteriores[i] && anteriores[i].texto !== f.texto;
          if (clase === "esp") return f.texto;
          return `<i class="${marca}${cambia ? " gira" : ""}"${cambia ? ` style="--n:${n++}"` : ""}>${T.escapar(f.texto)}</i>`;
        })
        .join("")}\n`;
    };
    const cargar = () => {
      tocado = false;
      escribir(T.traducir(I, datosPortada.prog[programa].c, idioma));
      revisar();
    };
    area.addEventListener("input", () => {
      tocado = true;
      codigo.innerHTML = `${pintar(T.fichas(area.value), idiomaDe(area.value))}\n`;
      revisar();
    });
    area.addEventListener("keydown", (e) => {
      if (e.key !== "Tab" || e.shiftKey || !tocado) return;
      e.preventDefault();
      area.setRangeText("    ", area.selectionStart, area.selectionEnd, "end");
      area.dispatchEvent(new Event("input"));
    });
    oyentes.push((c) => {
      const antes = T.fichas(area.value);
      const despues = T.traducir(I, area.value, c);
      if (despues) escribir(despues, despues.length === antes.length ? antes : null);
    });
    $$("[data-prog]").forEach((b) =>
      b.addEventListener("click", () => {
        marcar($$("[data-prog]"), b);
        programa = b.dataset.prog;
        cargar();
      }),
    );
    baja.addEventListener("click", () => {
      const a = document.createElement("a");
      a.href = URL.createObjectURL(new Blob([area.value], { type: "text/plain" }));
      a.download = "mi_programa.hez";
      a.click();
      setTimeout(() => URL.revokeObjectURL(a.href), 1000);
    });
    cargar();
  }

  const error = $(".error");
  if (error) {
    let cual = "fallo";
    const dibujar = () => {
      error.innerHTML = datosPortada[cual][idioma]
        .split("\n")
        .map((l) => {
          const e = T.escapar(l);
          if (/^\S+ E\d+:/.test(l)) return e.replace(/^(\S+ E\d+:)/, '<span class="rojo">$1</span>');
          if (/^\s*--/.test(l)) return `<span class="gris">${e}</span>`;
          if (/^\s*│\s+\^/.test(l)) return e.replace(/(\^+)/, '<span class="sub">$1</span>');
          return e;
        })
        .join("\n");
    };
    $$("[data-fallo]").forEach((b) =>
      b.addEventListener("click", () => {
        marcar($$("[data-fallo]"), b);
        cual = b.dataset.fallo;
        dibujar();
      }),
    );
    oyentes.push(dibujar);
    dibujar();
  }

  const datosCarrera = $("#datos-carrera");
  if (datosCarrera) {
    const datos = JSON.parse(datosCarrera.textContent);
    const correr = $(".correr");
    const saltar = $(".saltar");
    let actual = datos[0];
    let cuadro = 0;
    const formato = (s) => `${s.toFixed(s < 10 ? 2 : 1).replace(".", X.coma)} s`;
    const estado = (seg) => {
      let todas = true;
      $$(".pista").forEach((p) => {
        const total = actual[p.dataset.k];
        const k = Math.min(1, seg / total);
        if (k < 1) todas = false;
        $("i", p).style.clipPath = `inset(0 ${(1 - k) * 100}% 0 0)`;
        $("output", p).textContent = k < 1 ? formato(seg) : `${total.toFixed(3).replace(".", X.coma)} s`;
      });
      return todas;
    };
    const acabar = () => {
      cancelAnimationFrame(cuadro);
      correr.disabled = false;
      $("span", correr).textContent = X.repetir;
      saltar.hidden = true;
    };
    const salir = () => {
      cancelAnimationFrame(cuadro);
      correr.disabled = true;
      $("span", correr).textContent = X.marcha;
      saltar.hidden = false;
      const t0 = performance.now();
      const paso = (t) => {
        if (estado((t - t0) / 1000)) acabar();
        else cuadro = requestAnimationFrame(paso);
      };
      cuadro = requestAnimationFrame(paso);
    };
    correr.addEventListener("click", salir);
    saltar.addEventListener("click", () => {
      estado(Infinity);
      acabar();
    });
    $$("[data-carrera]").forEach((b) =>
      b.addEventListener("click", () => {
        marcar($$("[data-carrera]"), b);
        actual = datos.find((d) => d.p === b.dataset.carrera);
        salir();
      }),
    );
    if (quieto) estado(Infinity);
    else {
      const mira = new IntersectionObserver(
        (e) => {
          if (!e[0].isIntersecting) return;
          mira.disconnect();
          salir();
        },
        { threshold: 0.6 },
      );
      mira.observe($(".pistas"));
    }
  }

  const app = $(".app");
  if (app) {
    const video = $("video", app);
    let cerca = false;
    const mover = () => {
      if (cerca && !quieto) video.play().catch(() => {});
      else video.pause();
    };
    if (quieto) video.controls = true;
    new IntersectionObserver((e) => {
      cerca = e[0].isIntersecting;
      mover();
    }).observe(video);
    $$("[data-escena]").forEach((b) =>
      b.addEventListener("click", () => {
        marcar($$("[data-escena]"), b);
        video.poster = `${base}recursos/clips/${b.dataset.escena}.webp`;
        $("source", video).src = `${base}recursos/clips/${b.dataset.escena}.mp4`;
        video.load();
        mover();
        $(".escena-texto span").textContent = b.dataset.texto;
        $(".escena-texto b").textContent = `${b.dataset.ms} ${X.ms}`;
      }),
    );
  }

  const consola = $(".consola pre");
  if (consola) {
    let turno = 0;
    const mostrar = (n) => {
      const { o, s } = datosPortada.ordenes[n];
      const yo = ++turno;
      const orden = `$ ${o}`;
      const todo = (k) => `<span class="entra-orden">${T.escapar(orden.slice(0, k))}</span>`;
      if (quieto) {
        consola.innerHTML = `${todo(orden.length)}\n\n${T.escapar(s)}`;
        return;
      }
      let k = 2;
      const paso = () => {
        if (yo !== turno) return;
        consola.innerHTML = todo(k);
        if (k++ < orden.length) setTimeout(paso, 18);
        else setTimeout(() => yo === turno && (consola.innerHTML = `${todo(orden.length)}\n\n${T.escapar(s)}`), 160);
      };
      paso();
    };
    $$("[data-orden]").forEach((b) =>
      b.addEventListener("click", () => {
        marcar($$("[data-orden]"), b);
        mostrar(+b.dataset.orden);
      }),
    );
    mostrar(0);
  }

  $$("[data-so]").forEach((b) =>
    b.addEventListener("click", () => {
      marcar($$("[data-so]"), b);
      $$("[data-de]").forEach((d) => (d.hidden = d.dataset.de !== b.dataset.so));
    }),
  );
  const so = /Mac/.test(navigator.platform) ? "mac" : /Linux/.test(navigator.platform) && !/Android/.test(navigator.userAgent) ? "deb" : null;
  if (so) $(`[data-so="${so}"]`)?.click();

  $$(".copiar").forEach((b) =>
    b.addEventListener("click", async () => {
      const marco = b.parentElement;
      const texto = $("textarea", marco)?.value ?? $("code", marco).textContent;
      try {
        await navigator.clipboard.writeText(texto);
      } catch {
        return;
      }
      b.classList.add("bien");
      b.setAttribute("aria-label", X.copiado);
      setTimeout(() => {
        b.classList.remove("bien");
        b.setAttribute("aria-label", X.copiar);
      }, 1400);
    }),
  );

  $$(".codigo .cambia").forEach((s) => {
    const codigo = $("code", s.closest(".codigo"));
    const original = codigo.textContent;
    const html = codigo.innerHTML;
    s.addEventListener("change", () => {
      codigo.innerHTML = s.value ? pintar(T.traducir(I, original, s.value), s.value) : html;
    });
  });

  $$("[data-filtra]").forEach((campo) => {
    const filas = $$(campo.dataset.filtra);
    const plano = (t) => t.normalize("NFD").replace(/[\u0300-\u036f]/g, "").toLowerCase();
    const textos = filas.map((f) => plano(f.textContent));
    campo.addEventListener("input", () => {
      const q = plano(campo.value.trim());
      filas.forEach((f, i) => (f.hidden = !textos[i].includes(q)));
    });
  });

  const abrirDestino = () => {
    const d = location.hash && document.getElementById(decodeURIComponent(location.hash.slice(1)));
    if (d && d.tagName === "DETAILS") d.open = true;
  };
  addEventListener("hashchange", abrirDestino);
  abrirDestino();

  if (matchMedia("(max-width: 1060px)").matches) $(".lateral details")?.removeAttribute("open");
  const aqui = $(".lateral [aria-current]");
  if (aqui) $(".lateral").scrollTop = aqui.offsetTop - 220;

  const enlaces = new Map($$(".indice a").map((a) => [decodeURIComponent(a.hash.slice(1)), a]));
  if (enlaces.size) {
    const metas = [...enlaces.keys()].map((id) => document.getElementById(id)).filter(Boolean);
    const seguir = () => {
      const y = metas.filter((m) => m.getBoundingClientRect().top < 140).at(-1) ?? metas[0];
      enlaces.forEach((a, id) => a.classList.toggle("aqui", id === y.id));
    };
    addEventListener("scroll", seguir, { passive: true });
    seguir();
  }

  const busca = $(".buscador");
  const campo = $("input", busca);
  const lista = $("ol", busca);
  const plano = (t) => t.normalize("NFD").replace(/[\u0300-\u036f]/g, "").toLowerCase();
  let indice = null;
  const abrir = () => {
    if (busca.open) return;
    busca.showModal();
    campo.select();
    if (window.INDICE || indice) return;
    const s = document.createElement("script");
    s.src = `${base}indice.js`;
    s.onload = () => buscar();
    document.head.append(s);
  };
  function buscar() {
    const q = plano(campo.value.trim());
    lista.innerHTML = "";
    if (!q || !window.INDICE) return;
    indice ??= window.INDICE.map((e) => ({ e, t: plano(e.t), x: plano(`${e.x} ${e.p}`) }));
    const palabras = q.split(/\s+/);
    const hallados = indice
      .map(({ e, t, x }) => {
        if (!palabras.every((p) => t.includes(p) || x.includes(p))) return null;
        return { e, n: (t === q ? 100 : 0) + (t.startsWith(q) ? 40 : 0) + (t.includes(q) ? 20 : 0) + (x.includes(q) ? 5 : 0) - t.length / 50 };
      })
      .filter(Boolean)
      .sort((a, b) => b.n - a.n)
      .slice(0, 24);
    for (const { e } of hallados) {
      const li = document.createElement("li");
      const a = document.createElement("a");
      a.href = base + e.u;
      a.append(Object.assign(document.createElement("b"), { textContent: e.t }));
      a.append(Object.assign(document.createElement("em"), { textContent: e.t === e.p ? "" : e.p }));
      a.append(Object.assign(document.createElement("small"), { textContent: e.x }));
      a.addEventListener("click", () => busca.close());
      li.append(a);
      lista.append(li);
    }
    if (!hallados.length) lista.append(Object.assign(document.createElement("li"), { className: "nada", textContent: X.nada.replace("{q}", () => campo.value) }));
    else $("a", lista).classList.add("aqui");
  }
  campo.addEventListener("input", buscar);
  busca.addEventListener("keydown", (e) => {
    const as = $$("a", lista);
    if (!as.length || !["ArrowDown", "ArrowUp", "Enter"].includes(e.key)) return;
    const i = as.findIndex((a) => a.classList.contains("aqui"));
    e.preventDefault();
    if (e.key === "Enter") return as[Math.max(0, i)].click();
    const n = (i + (e.key === "ArrowDown" ? 1 : -1) + as.length) % as.length;
    as.forEach((a, k) => a.classList.toggle("aqui", k === n));
    as[n].scrollIntoView({ block: "nearest" });
  });
  busca.addEventListener("click", (e) => e.target === busca && busca.close());
  $(".abre-busca").addEventListener("click", abrir);
  const pedido = new URLSearchParams(location.search).get("buscar");
  if (pedido) {
    campo.value = pedido;
    abrir();
  }
  const lenguas = $(".lenguas");
  document.addEventListener("click", (e) => !lenguas.contains(e.target) && lenguas.removeAttribute("open"));
  addEventListener("keydown", (e) => {
    const enCampo = /^(INPUT|TEXTAREA|SELECT)$/.test(document.activeElement?.tagName);
    if ((e.key.toLowerCase() === "k" && (e.ctrlKey || e.metaKey)) || (e.key === "/" && !enCampo)) {
      e.preventDefault();
      abrir();
    }
  });
})();
