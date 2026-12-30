// alang VS Code eklentisi: `alang lsp` dil sunucusuna bağlanan küçük bir LSP istemcisi.
// Dış bağımlılık yoktur (vscode-languageclient gerekmez).
"use strict";

const vscode = require("vscode");
const cp = require("child_process");
const fs = require("fs");
const path = require("path");

let client = null;

class Client {
  constructor(command, output) {
    this.output = output;
    this.nextId = 1;
    this.pending = new Map();
    this.buffer = Buffer.alloc(0);
    this.diagnostics = vscode.languages.createDiagnosticCollection("alang");
    const cfg = vscode.workspace.getConfiguration("alang").get("language", "auto");
    const lang = cfg === "auto" ? (vscode.env.language.startsWith("tr") ? "tr" : "en") : cfg;
    this.proc = cp.spawn(command, ["lsp"], { stdio: ["pipe", "pipe", "pipe"], env: Object.assign({}, process.env, { ALANG_LANG: lang }) });
    this.proc.on("error", (e) => {
      vscode.window.showErrorMessage(
        `alang dil sunucusu başlatılamadı (${command}): ${e.message}. ` +
          "Ayarlardan 'alang.serverPath' değerini derleyicinin yoluna ayarlayın."
      );
    });
    this.proc.on("exit", (code) => {
      this.output.appendLine(`alang lsp kapandı (çıkış kodu ${code})`);
      for (const { reject } of this.pending.values()) reject(new Error("sunucu kapandı"));
      this.pending.clear();
    });
    this.proc.stderr.on("data", (d) => this.output.append(d.toString()));
    this.proc.stdout.on("data", (d) => this.onData(d));
  }

  onData(chunk) {
    this.buffer = Buffer.concat([this.buffer, chunk]);
    for (;;) {
      const sep = this.buffer.indexOf("\r\n\r\n");
      if (sep < 0) return;
      const header = this.buffer.slice(0, sep).toString("ascii");
      const m = /Content-Length:\s*(\d+)/i.exec(header);
      if (!m) {
        this.buffer = this.buffer.slice(sep + 4);
        continue;
      }
      const len = parseInt(m[1], 10);
      if (this.buffer.length < sep + 4 + len) return;
      const body = this.buffer.slice(sep + 4, sep + 4 + len).toString("utf8");
      this.buffer = this.buffer.slice(sep + 4 + len);
      let msg;
      try {
        msg = JSON.parse(body);
      } catch (e) {
        this.output.appendLine("geçersiz ileti: " + body);
        continue;
      }
      this.onMessage(msg);
    }
  }

  onMessage(msg) {
    if (msg.id !== undefined && this.pending.has(msg.id)) {
      const { resolve, reject } = this.pending.get(msg.id);
      this.pending.delete(msg.id);
      if (msg.error) reject(new Error(msg.error.message));
      else resolve(msg.result);
      return;
    }
    if (msg.method === "textDocument/publishDiagnostics") {
      const uri = vscode.Uri.parse(msg.params.uri);
      const list = msg.params.diagnostics.map((d) => {
        const diag = new vscode.Diagnostic(toRange(d.range), d.message, vscode.DiagnosticSeverity.Error);
        diag.source = "alang";
        return diag;
      });
      this.diagnostics.set(uri, list);
    }
  }

  write(msg) {
    if (!this.proc.stdin.writable) return;
    const body = Buffer.from(JSON.stringify(msg), "utf8");
    this.proc.stdin.write(`Content-Length: ${body.length}\r\n\r\n`);
    this.proc.stdin.write(body);
  }

  request(method, params) {
    const id = this.nextId++;
    return new Promise((resolve, reject) => {
      this.pending.set(id, { resolve, reject });
      this.write({ jsonrpc: "2.0", id, method, params });
    });
  }

  notify(method, params) {
    this.write({ jsonrpc: "2.0", method, params });
  }

  async stop() {
    try {
      await Promise.race([this.request("shutdown", null), new Promise((r) => setTimeout(r, 1000))]);
      this.notify("exit", null);
    } catch (_) {
      // sunucu zaten kapanmış
    }
    this.diagnostics.dispose();
    setTimeout(() => this.proc.kill(), 500);
  }
}

function toRange(r) {
  return new vscode.Range(r.start.line, r.start.character, r.end.line, r.end.character);
}

function toLocation(loc) {
  return new vscode.Location(vscode.Uri.parse(loc.uri), toRange(loc.range));
}

function docParams(doc, pos) {
  const p = { textDocument: { uri: doc.uri.toString() } };
  if (pos) p.position = { line: pos.line, character: pos.character };
  return p;
}

/// Derleyiciyi bul: ayar > çalışma alanındaki target/release/alang > PATH'teki alang.
function findServer() {
  const configured = vscode.workspace.getConfiguration("alang").get("serverPath");
  if (configured) return configured;
  for (const folder of vscode.workspace.workspaceFolders || []) {
    for (const rel of ["target/release/alang", "target/debug/alang"]) {
      const p = path.join(folder.uri.fsPath, rel);
      if (fs.existsSync(p)) return p;
    }
  }
  return "alang";
}

const SYMBOL_KINDS = {
  6: vscode.SymbolKind.Method,
  10: vscode.SymbolKind.Enum,
  11: vscode.SymbolKind.Interface,
  12: vscode.SymbolKind.Function,
  14: vscode.SymbolKind.Constant,
  23: vscode.SymbolKind.Struct,
};

const COMPLETION_KINDS = {
  3: vscode.CompletionItemKind.Function,
  6: vscode.CompletionItemKind.Variable,
  7: vscode.CompletionItemKind.Class,
  14: vscode.CompletionItemKind.Keyword,
  20: vscode.CompletionItemKind.EnumMember,
  21: vscode.CompletionItemKind.Constant,
};

function activate(context) {
  const output = vscode.window.createOutputChannel("alang");
  const selector = { language: "alang" };
  const isAlang = (doc) => doc.languageId === "alang" && doc.uri.scheme === "file";
  const timers = new Map();

  const start = async () => {
    const command = findServer();
    output.appendLine(`alang lsp başlatılıyor: ${command}`);
    client = new Client(command, output);
    try {
      await client.request("initialize", {
        processId: process.pid,
        rootUri: (vscode.workspace.workspaceFolders || []).length ? vscode.workspace.workspaceFolders[0].uri.toString() : null,
        capabilities: {},
      });
    } catch (e) {
      output.appendLine("başlatılamadı: " + e.message);
      return;
    }
    client.notify("initialized", {});
    for (const doc of vscode.workspace.textDocuments) if (isAlang(doc)) open(doc);
  };

  const open = (doc) => {
    if (!client) return;
    client.notify("textDocument/didOpen", {
      textDocument: { uri: doc.uri.toString(), languageId: "alang", version: doc.version, text: doc.getText() },
    });
  };

  context.subscriptions.push(
    vscode.workspace.onDidOpenTextDocument((doc) => isAlang(doc) && open(doc)),
    vscode.workspace.onDidChangeTextDocument((ev) => {
      const doc = ev.document;
      if (!isAlang(doc) || !client) return;
      // yazarken her tuşta değil, kısa bir duraklamadan sonra denetle
      const key = doc.uri.toString();
      clearTimeout(timers.get(key));
      timers.set(
        key,
        setTimeout(() => {
          client.notify("textDocument/didChange", {
            textDocument: { uri: key, version: doc.version },
            contentChanges: [{ text: doc.getText() }],
          });
        }, 250)
      );
    }),
    vscode.workspace.onDidSaveTextDocument((doc) => {
      if (isAlang(doc) && client) client.notify("textDocument/didSave", { textDocument: { uri: doc.uri.toString() } });
    }),
    vscode.workspace.onDidCloseTextDocument((doc) => {
      if (isAlang(doc) && client) client.notify("textDocument/didClose", { textDocument: { uri: doc.uri.toString() } });
    }),

    vscode.languages.registerHoverProvider(selector, {
      async provideHover(doc, pos) {
        if (!client) return null;
        const r = await client.request("textDocument/hover", docParams(doc, pos));
        if (!r) return null;
        return new vscode.Hover(new vscode.MarkdownString(r.contents.value));
      },
    }),
    vscode.languages.registerDefinitionProvider(selector, {
      async provideDefinition(doc, pos) {
        if (!client) return null;
        const r = await client.request("textDocument/definition", docParams(doc, pos));
        return r ? toLocation(r) : null;
      },
    }),
    vscode.languages.registerDocumentSymbolProvider(selector, {
      async provideDocumentSymbols(doc) {
        if (!client) return [];
        const r = (await client.request("textDocument/documentSymbol", docParams(doc))) || [];
        return r.map(
          (s) =>
            new vscode.SymbolInformation(s.name, SYMBOL_KINDS[s.kind] || vscode.SymbolKind.Variable, "", toLocation(s.location))
        );
      },
    }),
    vscode.languages.registerCompletionItemProvider(selector, {
      async provideCompletionItems(doc, pos) {
        if (!client) return [];
        const r = (await client.request("textDocument/completion", docParams(doc, pos))) || [];
        return r.map((c) => {
          const item = new vscode.CompletionItem(c.label, COMPLETION_KINDS[c.kind] || vscode.CompletionItemKind.Text);
          if (c.detail) item.detail = c.detail;
          return item;
        });
      },
    }),

    vscode.commands.registerCommand("alang.run", async () => {
      const editor = vscode.window.activeTextEditor;
      if (!editor || editor.document.languageId !== "alang") {
        vscode.window.showWarningMessage("Önce bir .al dosyası açın.");
        return;
      }
      await editor.document.save();
      const term = vscode.window.terminals.find((t) => t.name === "alang") || vscode.window.createTerminal("alang");
      term.show(true);
      const q = (s) => `'${s.replace(/'/g, "'\\''")}'`;
      term.sendText(`${q(findServer())} run ${q(editor.document.uri.fsPath)}`);
    }),
    vscode.commands.registerCommand("alang.restartServer", async () => {
      if (client) await client.stop();
      client = null;
      await start();
    }),
    { dispose: () => client && client.stop() }
  );

  start();
}

function deactivate() {
  return client ? client.stop() : undefined;
}

module.exports = { activate, deactivate };
