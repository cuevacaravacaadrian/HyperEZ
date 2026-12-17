(function (raiz) {
  const LETRA = /[\p{L}_]/u;
  const PARTE = /[\p{L}\p{N}_]/u;
  const FICHA =
    /(?<com>--[^\n]*)|(?<dir>^#[a-z]{2}\b)|(?<car>'(?:[^'\\\n]|\\[^\n])+')|(?<num>\b\d[\d_]*(?:\.\d[\d_]*)?(?:[eE][+-]?\d+)?\b|\b0x[\da-fA-F_]+\b|\b0b[01_]+\b)|(?<ide>[\p{L}_][\p{L}\p{N}_]*)|(?<esp>\s+)|(?<sig>->|=>|\.\.<|\.\.|&&|\|\||[-+*/%]=|[=!<>]=|[^\s])/uy;

  function preparar(datos) {
    const idiomas = {};
    for (const [codigo, d] of Object.entries(datos)) {
      const palabras = new Map();
      const escritura = new Map();
      for (const [clave, formas] of Object.entries(d.palabras)) {
        escritura.set(clave, formas[0]);
        for (const f of formas) palabras.set(f, clave);
      }
      const canonico = new Map();
      const alias = new Map();
      for (const [a, c] of Object.entries(d.nombres)) {
        canonico.set(a, c);
        if (!alias.has(c) || (!/[^\x00-\x7f]/.test(alias.get(c)) && /[^\x00-\x7f]/.test(a) && plano(a) === alias.get(c))) alias.set(c, a);
      }
      idiomas[codigo] = { codigo, nombre: d.nombre, palabras, escritura, canonico, alias };
    }
    return idiomas;
  }

  function plano(texto) {
    return texto.normalize("NFD").replace(/[\u0300-\u036f]/g, "");
  }

  function fichas(codigo) {
    const salida = [];
    leer(codigo, 0, salida, false);
    return salida;
  }

  function leer(t, i, salida, dentro) {
    let hondo = 0;
    while (i < t.length) {
      if (dentro && t[i] === "}" && hondo === 0) return i;
      if (t[i] === "{") hondo++;
      if (t[i] === "}") hondo--;
      if (t[i] === '"') {
        i = cadena(t, i, salida);
        continue;
      }
      FICHA.lastIndex = i;
      const m = FICHA.exec(t);
      const tipo = Object.keys(m.groups).find((g) => m.groups[g] !== undefined);
      const directiva = t[i] === "#" && /^#[a-z]{2}\b/.test(t.slice(i, i + 4)) && t.slice(0, i).trim() === "";
      if (directiva) {
        salida.push({ tipo: "dir", texto: t.slice(i, i + 3) });
        i += 3;
        continue;
      }
      salida.push({ tipo, texto: m[0] });
      i += m[0].length;
    }
    return i;
  }

  function cadena(t, i, salida) {
    const cierre = t.startsWith('"""', i) ? '"""' : '"';
    let trozo = cierre;
    i += cierre.length;
    while (i < t.length) {
      if (t.startsWith(cierre, i)) {
        salida.push({ tipo: "cad", texto: trozo + cierre });
        return i + cierre.length;
      }
      if (t[i] === "\\") {
        trozo += t.slice(i, i + 2);
        i += 2;
        continue;
      }
      if (t[i] === "{") {
        salida.push({ tipo: "cad", texto: trozo });
        salida.push({ tipo: "sig", texto: "{" });
        i = leer(t, i + 1, salida, true);
        if (t[i] === "}") salida.push({ tipo: "sig", texto: "}" });
        i++;
        trozo = "";
        continue;
      }
      trozo += t[i++];
    }
    if (trozo) salida.push({ tipo: "cad", texto: trozo });
    return i;
  }

  function nombre(texto, origen, destino) {
    const clave = origen.palabras.get(texto);
    if (clave) return destino.escritura.get(clave) ?? texto;
    const canonico = origen.canonico.get(texto) ?? texto;
    return destino.alias.get(canonico) ?? canonico;
  }

  function declarados(codigo) {
    const limpio = codigo.replace(/--[^\n]*/g, "").replace(/"(?:[^"\\]|\\.)*"/g, '""');
    const campos = new Set();
    const variantes = new Set();
    const sueltos = new Set();
    const nombres = (t, donde) => {
      for (const m of t.matchAll(/(?:^|[,(\n]|\bvar\s)\s*([\p{L}_][\p{L}\p{N}_]*)\s*:/gu)) donde.add(m[1]);
    };
    for (const m of limpio.matchAll(/^(?:pub )?\p{Lu}[\p{L}\p{N}_]*(?:\[[^\]]*\])?\s*\{([^}]*)\}/gmu)) {
      nombres(m[1].replace(/^\s*\|.*$/gm, ""), campos);
      for (const v of m[1].matchAll(/\|\s*([\p{L}_][\p{L}\p{N}_]*)(?:\(([^)]*)\))?/gu)) {
        variantes.add(v[1]);
        nombres(v[2] ?? "", campos);
      }
    }
    for (const m of limpio.matchAll(/^(?:pub )?([\p{L}_][\p{L}\p{N}_]*)(?:\[[^\]\n]*\])?(\.[\p{L}_][\p{L}\p{N}_]*!?)?\(([^)]*)\)/gmu)) {
      if (!m[2] && !/^\p{Lu}/u.test(m[1])) sueltos.add(m[1]);
      nombres(m[3], sueltos);
    }
    for (const m of limpio.matchAll(/^[ \t]*(?:var[ \t]+)?([\p{L}_][\p{L}\p{N}_]*)[ \t]*(?::[^=\n]+)?=(?![=>])/gmu)) sueltos.add(m[1]);
    return { campos, variantes, sueltos };
  }

  function esSuyo(suyos, lista, i) {
    const t = lista[i].texto;
    const sigue = lista[i + 1]?.texto;
    if (lista[i - 1]?.texto !== ".") return suyos.sueltos.has(t) || (sigue === ":" && suyos.campos.has(t)) || (suyos.variantes.has(t) && lista[i - 2]?.texto === "|");
    if (sigue === "!") return false;
    return suyos.variantes.has(t) || (sigue !== "(" && suyos.campos.has(t));
  }

  function traducir(idiomas, codigo, a) {
    const lista = fichas(codigo);
    const directiva = lista.find((f) => f.tipo === "dir");
    const de = directiva ? directiva.texto.slice(1) : "en";
    const origen = idiomas[de];
    const destino = idiomas[a];
    if (!origen || !destino) return null;
    const suyos = declarados(codigo);
    const propio = (i) => {
      const n = lista[i].texto;
      return !origen.palabras.has(n) && (origen.canonico.get(n) ?? n) !== "main" && esSuyo(suyos, lista, i);
    };
    const salida = lista.map((f, i) => {
      if (f.tipo === "dir") return { tipo: "dir", texto: `#${a}` };
      if (f.tipo === "ide" && !propio(i)) return { ...f, texto: nombre(f.texto, origen, destino) };
      return f;
    });
    if (!directiva) salida.unshift({ tipo: "dir", texto: `#${a}` }, { tipo: "esp", texto: "\n" });
    return salida;
  }

  function clase(f, siguiente, idiomas, codigo) {
    if (f.tipo !== "ide") return f.tipo;
    const i = idiomas[codigo];
    if (i && i.palabras.has(f.texto)) return "pal";
    if (/^\p{Lu}/u.test(f.texto)) return "tip";
    if (siguiente && /^[(!]/.test(siguiente.texto)) return "fun";
    return "ide";
  }

  function escapar(texto) {
    return texto.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
  }

  function pintar(lista, idiomas, codigo) {
    return lista
      .map((f, i) => {
        if (f.tipo === "esp" || f.tipo === "ide" ) {
          const c = clase(f, lista[i + 1], idiomas, codigo);
          return c === "esp" || c === "ide" ? escapar(f.texto) : `<i class="${c}">${escapar(f.texto)}</i>`;
        }
        return `<i class="${f.tipo}">${escapar(f.texto)}</i>`;
      })
      .join("");
  }

  const api = { preparar, fichas, traducir, clase, pintar, escapar };
  if (typeof module !== "undefined" && module.exports) module.exports = api;
  else raiz.Traductor = api;
})(typeof window === "undefined" ? globalThis : window);
