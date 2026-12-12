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
  for (const ws of vscode.workspace.workspaceFolders || []) {
    candidatas.push(path.join(ws.uri.fsPath, 'target', 'release'));
    candidatas.push(path.join(ws.uri.fsPath, 'target', 'debug'));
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

function citar(ruta) {
  return process.platform === 'win32' ? `"${ruta}"` : `'${ruta.replace(/'/g, "'\\''")}'`;
}

async function enTerminal(orden, extra) {
  const editor = vscode.window.activeTextEditor;
  if (!editor || editor.document.languageId !== 'hez') {
    vscode.window.showInformationMessage(t('Abre un archivo .hez.', 'Open a .hez file.'));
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
  let terminal = vscode.window.terminals.find((x) => x.name === 'HyperEZ');
  if (!terminal) {
    terminal = vscode.window.createTerminal({ name: 'HyperEZ', env: entornoServidor() });
  }
  terminal.show(true);
  const prefijo = process.platform === 'win32' ? '& ' : '';
  terminal.sendText(`${prefijo}${citar(hez)} ${orden} ${citar(objetivo)}${extra ? ' ' + extra : ''}`);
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
    vscode.commands.registerCommand('hyperez.reiniciarServidor', async () => {
      if (cliente) {
        await cliente.stop();
        cliente = undefined;
      }
      iniciarCliente(contexto);
    }),
    vscode.tasks.registerTaskProvider('hez', new ProveedorTareas())
  );
}

function deactivate() {
  return cliente ? cliente.stop() : undefined;
}

module.exports = { activate, deactivate };
