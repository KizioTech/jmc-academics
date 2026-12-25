import http from 'node:http';
import fs from 'node:fs';
import path from 'node:path';
import zlib from 'node:zlib';
import { spawn } from 'node:child_process';

const args = process.argv.slice(2);
const root = path.resolve(args[0] || 'dist');
const port = Number(args[1] || process.env.PORT || 4173);
const openBrowser = args.includes('--open');

const types = {
  '.html': 'text/html; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.js': 'text/javascript; charset=utf-8',
  '.json': 'application/json; charset=utf-8',
  '.svg': 'image/svg+xml',
  '.png': 'image/png',
  '.gif': 'image/gif',
  '.jpg': 'image/jpeg',
  '.jpeg': 'image/jpeg',
  '.webp': 'image/webp',
  '.woff2': 'font/woff2',
  '.woff': 'font/woff',
  '.ttf': 'font/ttf',
  '.xml': 'application/xml; charset=utf-8',
  '.txt': 'text/plain; charset=utf-8',
};
const compressible = new Set(['.html', '.css', '.js', '.json', '.svg', '.xml', '.txt']);

if (!fs.existsSync(path.join(root, 'index.html'))) {
  console.error(`No built site found at ${root}. Run ./preview.sh (Linux/macOS), preview.cmd (Windows), or jmc build first.`);
  process.exit(1);
}

function sendText(res, status, text) {
  res.writeHead(status, { 'content-type': 'text/plain; charset=utf-8' });
  res.end(text);
}

const server = http.createServer((req, res) => {
  let pathname;
  try {
    pathname = decodeURIComponent(new URL(req.url, 'http://localhost').pathname);
  } catch {
    sendText(res, 400, 'Bad request');
    return;
  }

  let file = path.resolve(root, pathname.replace(/^\/+/, ''));
  if (file !== root && !file.startsWith(root + path.sep)) {
    sendText(res, 403, 'Forbidden');
    return;
  }
  if (pathname.endsWith('/')) file = path.join(file, 'index.html');
  if (fs.existsSync(file) && fs.statSync(file).isDirectory()) {
    file = path.join(file, 'index.html');
  }

  let status = 200;
  if (!fs.existsSync(file) || !fs.statSync(file).isFile()) {
    status = 404;
    file = path.join(root, '404.html');
    if (!fs.existsSync(file)) {
      sendText(res, 404, 'Not found');
      return;
    }
  }

  let body = fs.readFileSync(file);
  const ext = path.extname(file).toLowerCase();
  const headers = {
    'content-type': types[ext] || 'application/octet-stream',
    'cache-control': 'no-cache',
    'x-content-type-options': 'nosniff',
  };
  if (compressible.has(ext) && /\bgzip\b/.test(req.headers['accept-encoding'] || '')) {
    body = zlib.gzipSync(body);
    headers['content-encoding'] = 'gzip';
    headers['vary'] = 'Accept-Encoding';
  }
  res.writeHead(status, headers);
  res.end(req.method === 'HEAD' ? undefined : body);
});

function openInBrowser(url) {
  let command;
  let commandArgs;
  if (process.platform === 'win32') {
    command = 'cmd';
    commandArgs = ['/c', 'start', '', url];
  } else if (process.platform === 'darwin') {
    command = 'open';
    commandArgs = [url];
  } else {
    command = 'xdg-open';
    commandArgs = [url];
  }
  const child = spawn(command, commandArgs, { detached: true, stdio: 'ignore' });
  child.on('error', () => console.log(`Open this URL in your browser: ${url}`));
  child.unref();
}

server.on('error', (error) => {
  if (error.code === 'EADDRINUSE') {
    console.error(`Port ${port} is already in use. Try another port, for example: ./preview.sh --port 4174 (or preview.cmd -Port 4174 on Windows)`);
  } else {
    console.error(error.message);
  }
  process.exit(1);
});

server.listen(port, '127.0.0.1', () => {
  const url = `http://127.0.0.1:${port}/`;
  console.log(`JMC Academics preview: ${url}`);
  console.log('Press Ctrl+C to stop.');
  if (openBrowser) openInBrowser(url);
});
