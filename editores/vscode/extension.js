const vscode = require('vscode');
const path = require('path');
const fs = require('fs');
const { LanguageClient } = require('vscode-languageclient/node');

let cliente;
let salida;

const espanol = () => vscode.env.language.startsWith('es');
const t = (es, en) => (espanol() ? es : en);

function ejecutableEnCarpeta(carpeta) {
  const nombre = process.platform === 'win32' ? 'hez.exe' : 'hez';
  const ruta = path.join(carpeta, nombre);
  return fs.existsSync(ruta) ? ruta : null;
}

function rutaHez() {
  const configurada = vscode.workspace.getConfiguration('hyperez').get('compilador');
  if (configurada && fs.existsSync(configurada)) {
    return configurada;
  }
  for (const carpeta of (process.env.PATH || '').split(path.delimiter)) {
    const encontrada = carpeta && ejecutableEnCarpeta(carpeta);
    if (encontrada) {
      return encontrada;
    }
  }
  const casa = process.env.USERPROFILE || process.env.HOME || '';
  const candidatas = [
    path.join(casa, '.hyperez', 'bin'),
    process.env.LOCALAPPDATA ? path.join(process.env.LOCALAPPDATA, 'HyperEZ', 'bin') : '',
  ];
  if (vscode.workspace.isTrusted) {
    for (const ws of vscode.workspace.workspaceFolders || []) {
      candidatas.push(path.join(ws.uri.fsPath, 'target', 'release'));
      candidatas.push(path.join(ws.uri.fsPath, 'target', 'debug'));
    }
  }
  for (const carpeta of candidatas) {
    const encontrada = carpeta && ejecutableEnCarpeta(carpeta);
    if (encontrada) {
      return encontrada;
    }
  }
  return null;
}

function entornoServidor() {
  const idioma = vscode.workspace.getConfiguration('hyperez').get('idioma');
  const env = Object.assign({}, process.env);
  if (idioma) {
    env.HEZ_IDIOMA = idioma;
  }
  if (!vscode.workspace.isTrusted) {
    env.HEZ_SIN_DESCARGAS = '1';
  }
  return env;
}

function iniciarCliente(contexto) {
  const hez = rutaHez();
  if (!hez) {
    vscode.window.showWarningMessage(
      t(
        'No se encontró el compilador `hez`. Instala HyperEZ o indica su ruta en el ajuste «hyperez.compilador».',
        'The `hez` compiler was not found. Install HyperEZ or set its path in the "hyperez.compilador" setting.'
      )
    );
    return;
  }
  const ejecutable = { command: hez, args: ['lsp'], options: { env: entornoServidor() } };
  cliente = new LanguageClient(
    'hyperez',
    'HyperEZ',
    { run: ejecutable, debug: ejecutable },
    {
      documentSelector: [
        { scheme: 'file', language: 'hez' },
        { scheme: 'untitled', language: 'hez' },
      ],
      outputChannel: salida,
    }
  );
  cliente.start();
  contexto.subscriptions.push(cliente);
}

function objetivoDe(documento) {
  let carpeta = path.dirname(documento.uri.fsPath);
  while (true) {
    if (fs.existsSync(path.join(carpeta, 'hez.toml'))) {
      return carpeta;
    }
    const padre = path.dirname(carpeta);
    if (padre === carpeta) {
      return documento.uri.fsPath;
    }
    carpeta = padre;
  }
}

function confiable() {
  if (vscode.workspace.isTrusted) {
    return true;
  }
  vscode.window.showWarningMessage(
    t(
      'Esta carpeta no es de confianza. Marca la carpeta como de confianza para compilar y ejecutar su código.',
      'This folder is not trusted. Trust the folder to build and run its code.'
    )
  );
  return false;
}

let terminal;

async function enTerminal(orden, extra) {
  const editor = vscode.window.activeTextEditor;
  if (!editor || editor.document.languageId !== 'hez') {
    vscode.window.showInformationMessage(t('Abre un archivo .hez.', 'Open a .hez file.'));
    return;
  }
  if (!confiable()) {
    return;
  }
  const hez = rutaHez();
  if (!hez) {
    return;
  }
  if (editor.document.isUntitled) {
    vscode.window.showInformationMessage(t('Guarda el archivo antes de ejecutarlo.', 'Save the file before running it.'));
    return;
  }
  await editor.document.save();
  const objetivo = objetivoDe(editor.document);
  const argumentos = extra ? [orden, objetivo, extra] : [orden, objetivo];
  if (terminal) {
    terminal.dispose();
  }
  const directorio = fs.statSync(objetivo).isDirectory() ? objetivo : path.dirname(objetivo);
  terminal = vscode.window.createTerminal({
    name: `HyperEZ: ${orden}`,
    shellPath: hez,
    shellArgs: argumentos,
    cwd: directorio,
    env: entornoServidor(),
  });
  terminal.show(true);
}

async function nuevoProyecto() {
  const hez = rutaHez();
  if (!hez) {
    return;
  }
  const destino = await vscode.window.showOpenDialog({
    canSelectFolders: true,
    canSelectFiles: false,
    openLabel: t('Crear aquí', 'Create here'),
  });
  if (!destino || destino.length === 0) {
    return;
  }
  const nombre = await vscode.window.showInputBox({ prompt: t('Nombre del proyecto', 'Project name'), value: 'mi_programa' });
  if (!nombre) {
    return;
  }
  const idioma = espanol() ? 'es' : 'en';
  const proceso = require('child_process').spawnSync(hez, ['new', nombre, '--lang', idioma], {
    cwd: destino[0].fsPath,
    encoding: 'utf8',
  });
  if (proceso.status !== 0) {
    vscode.window.showErrorMessage(proceso.stderr || String(proceso.error));
    return;
  }
  const carpeta = vscode.Uri.file(path.join(destino[0].fsPath, nombre));
  await vscode.commands.executeCommand('vscode.openFolder', carpeta, { forceNewWindow: false });
}

class ProveedorTareas {
  provideTasks() {
    const tareas = [];
    for (const ws of vscode.workspace.workspaceFolders || []) {
      if (!fs.existsSync(path.join(ws.uri.fsPath, 'hez.toml'))) {
        continue;
      }
      for (const [orden, grupo] of [
        ['build', vscode.TaskGroup.Build],
        ['run', undefined],
        ['test', vscode.TaskGroup.Test],
        ['check', undefined],
      ]) {
        const tarea = this.crear({ type: 'hez', orden }, ws);
        if (grupo) {
          tarea.group = grupo;
        }
        tareas.push(tarea);
      }
    }
    return tareas;
  }

  resolveTask(tarea) {
    const ws = tarea.scope && tarea.scope.uri ? tarea.scope : (vscode.workspace.workspaceFolders || [])[0];
    return this.crear(tarea.definition, ws);
  }

  crear(definicion, ws) {
    const hez = rutaHez() || 'hez';
    const args = [definicion.orden];
    args.push(definicion.ruta || (ws ? ws.uri.fsPath : '.'));
    if (definicion.optimizado) {
      args.push('--release');
    }
    const ejecucion = new vscode.ProcessExecution(hez, args, { env: entornoServidor() });
    return new vscode.Task(definicion, ws || vscode.TaskScope.Workspace, definicion.orden, 'hez', ejecucion, ['$hez']);
  }
}

function rutaGdb() {
  const configurada = vscode.workspace.getConfiguration('hyperez').get('depurador');
  if (configurada && fs.existsSync(configurada)) {
    return configurada;
  }
  const nombre = process.platform === 'win32' ? 'gdb.exe' : 'gdb';
  const carpetas = (process.env.PATH || '').split(path.delimiter);
  if (process.platform === 'win32') {
    carpetas.push('C:\\msys64\\ucrt64\\bin', 'C:\\msys64\\mingw64\\bin', 'C:\\msys64\\clang64\\bin');
  }
  for (const carpeta of carpetas) {
    const ruta = carpeta && path.join(carpeta, nombre);
    if (ruta && fs.existsSync(ruta)) {
      return ruta;
    }
  }
  return null;
}

function construirParaDepurar(hez, objetivo) {
  return new Promise((resolver) => {
    const proceso = require('child_process').spawn(hez, ['build', objetivo], { env: entornoServidor() });
    let texto = '';
    proceso.stdout.on('data', (d) => (texto += d));
    proceso.stderr.on('data', (d) => (texto += d));
    proceso.on('error', (e) => resolver({ error: String(e) }));
    proceso.on('close', (codigo) => {
      if (codigo !== 0) {
        resolver({ error: texto });
        return;
      }
      const ultima = texto.trim().split(/\r?\n/).pop() || '';
      const separador = ultima.indexOf(': ');
      resolver(separador > 0 ? { ejecutable: ultima.slice(separador + 2).trim() } : { error: texto });
    });
  });
}

class ProveedorDepuracion {
  constructor(contexto) {
    this.contexto = contexto;
  }

  provideDebugConfigurations() {
    return [{ type: 'hez', request: 'launch', name: t('Depurar programa HyperEZ', 'Debug HyperEZ program'), programa: '${file}', args: [] }];
  }

  async resolveDebugConfiguration(carpeta, config) {
    if (!confiable()) {
      return undefined;
    }
    if (!vscode.extensions.getExtension('ms-vscode.cpptools')) {
      vscode.window.showErrorMessage(
        t(
          'Para depurar hace falta la extensión C/C++ de Microsoft (ms-vscode.cpptools), que controla gdb.',
          'Debugging needs the Microsoft C/C++ extension (ms-vscode.cpptools), which drives gdb.'
        )
      );
      return undefined;
    }
    const hez = rutaHez();
    const gdb = rutaGdb();
    if (!hez) {
      return undefined;
    }
    if (!gdb) {
      vscode.window.showErrorMessage(
        t('No se encontró gdb. Indica su ruta en el ajuste «hyperez.depurador».', 'gdb was not found. Set its path in the "hyperez.depurador" setting.')
      );
      return undefined;
    }
    const editorActivo = vscode.window.activeTextEditor;
    const sustituir = (texto) =>
      texto
        .replace(/\$\{file\}/g, editorActivo ? editorActivo.document.uri.fsPath : '')
        .replace(/\$\{workspaceFolder\}/g, carpeta ? carpeta.uri.fsPath : '');
    let programa = config.programa ? sustituir(config.programa) : '';
    if (config.cwd) {
      config.cwd = sustituir(config.cwd);
    }
    if (editorActivo && editorActivo.document.uri.fsPath === programa) {
      await editorActivo.document.save();
    }
    if (!programa) {
      const editor = vscode.window.activeTextEditor;
      if (!editor || editor.document.languageId !== 'hez') {
        vscode.window.showInformationMessage(t('Abre un archivo .hez.', 'Open a .hez file.'));
        return undefined;
      }
      await editor.document.save();
      programa = editor.document.uri.fsPath;
    }
    const objetivo = fs.existsSync(programa) && fs.statSync(programa).isFile() ? objetivoDe({ uri: vscode.Uri.file(programa) }) : programa;
    const resultado = await vscode.window.withProgress(
      { location: vscode.ProgressLocation.Window, title: t('Compilando para depurar…', 'Building for debugging…') },
      () => construirParaDepurar(hez, objetivo)
    );
    if (resultado.error) {
      salida.appendLine(resultado.error);
      salida.show(true);
      vscode.window.showErrorMessage(t('La compilación falló.', 'The build failed.'));
      return undefined;
    }
    const impresoras = path.join(this.contexto.extensionPath, 'gdb', 'hez_gdb.py').replace(/\\/g, '/');
    const ordenes = [{ text: '-enable-pretty-printing', ignoreFailures: true }];
    if (fs.existsSync(impresoras)) {
      ordenes.push({ text: `source ${impresoras}`, ignoreFailures: true });
    }
    const directorio = fs.existsSync(objetivo) && fs.statSync(objetivo).isDirectory() ? objetivo : path.dirname(objetivo);
    return {
      type: 'cppdbg',
      request: 'launch',
      name: config.name || 'HyperEZ',
      program: resultado.ejecutable,
      args: config.args || [],
      cwd: config.cwd || directorio,
      MIMode: 'gdb',
      miDebuggerPath: gdb,
      externalConsole: false,
      stopAtEntry: false,
      setupCommands: ordenes,
    };
  }
}

async function depurar() {
  const editor = vscode.window.activeTextEditor;
  if (!editor || editor.document.languageId !== 'hez') {
    vscode.window.showInformationMessage(t('Abre un archivo .hez.', 'Open a .hez file.'));
    return;
  }
  const carpeta = vscode.workspace.getWorkspaceFolder(editor.document.uri);
  await vscode.debug.startDebugging(carpeta, {
    type: 'hez',
    request: 'launch',
    name: t('Depurar programa HyperEZ', 'Debug HyperEZ program'),
    programa: editor.document.uri.fsPath,
    args: [],
  });
}

function activate(contexto) {
  salida = vscode.window.createOutputChannel('HyperEZ');
  iniciarCliente(contexto);
  contexto.subscriptions.push(
    vscode.commands.registerCommand('hyperez.ejecutar', () => enTerminal('run')),
    vscode.commands.registerCommand('hyperez.construir', () => enTerminal('build')),
    vscode.commands.registerCommand('hyperez.construirOptimizado', () => enTerminal('build', '--release')),
    vscode.commands.registerCommand('hyperez.probar', () => enTerminal('test')),
    vscode.commands.registerCommand('hyperez.comprobar', () => enTerminal('check')),
    vscode.commands.registerCommand('hyperez.nuevoProyecto', nuevoProyecto),
    vscode.window.onDidCloseTerminal((cerrada) => {
      if (cerrada === terminal) {
        terminal = undefined;
      }
    }),
    vscode.commands.registerCommand('hyperez.reiniciarServidor', async () => {
      if (cliente) {
        await cliente.stop();
        cliente = undefined;
      }
      iniciarCliente(contexto);
    }),
    vscode.tasks.registerTaskProvider('hez', new ProveedorTareas()),
    vscode.commands.registerCommand('hyperez.depurar', depurar),
    vscode.debug.registerDebugConfigurationProvider('hez', new ProveedorDepuracion(contexto))
  );
}

function deactivate() {
  return cliente ? cliente.stop() : undefined;
}

module.exports = { activate, deactivate };
