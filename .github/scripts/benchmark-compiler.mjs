#!/usr/bin/env node
// Benchmark the Typedown compiler by spawning the RPC server, sending a typedown_benchmark.build_all request over JSON-RPC/TCP, and printing the elapsed time and file count as JSON to stdout

import { createConnection } from 'node:net';
import { spawn } from 'node:child_process';

const bin = process.argv[2];
const root = process.argv[3];

if (!bin || !root) {
  process.stderr.write('Usage: benchmark-compiler.mjs <binary> <vault-root>\n');
  process.exit(1);
}

const server = spawn(bin, ['--root', root, '--fresh'], {
  stdio: ['pipe', 'pipe', 'pipe'],
});

server.on('error', (error) => {
  process.stderr.write(`Failed to start server: ${error.message}\n`);
  process.exit(1);
});

// Server prints "host:port" to stdout when ready
const address = await withTimeout(
  new Promise((resolve) => {
    let buffer = '';
    server.stdout.on('data', (chunk) => {
      buffer += chunk.toString();
      const match = buffer.match(/([\d.]+):(\d+)/);
      if (match) resolve({ host: match[1], port: parseInt(match[2]) });
    });
  }),
  30000,
  'Server did not print address within 30s',
);

const socket = createConnection(address.port, address.host);
await withTimeout(
  new Promise((resolve, reject) => {
    socket.on('connect', resolve);
    socket.on('error', reject);
  }),
  5000,
  'TCP connect timeout',
);

const start = performance.now();
const response = await rpcRequest(socket, 'typedown_benchmark.build_all', {});
const elapsed = Math.round(performance.now() - start);

socket.destroy();
server.kill();

const fileCount = response?.fileCount ?? 0;
process.stdout.write(JSON.stringify({ ms: elapsed, fileCount }) + '\n');

// -- helpers --

function rpcRequest (sock, method, params) {
  return withTimeout(new Promise((resolve, reject) => {
    const body = JSON.stringify({ jsonrpc: '2.0', id: 1, method, params });
    sock.write(`Content-Length: ${Buffer.byteLength(body)}\r\n\r\n${body}`);

    let buffer = '';
    sock.on('data', onData);
    sock.on('error', onError);

    function onData (chunk) {
      buffer += chunk.toString();

      // Parse Content-Length header to know when the full body has arrived
      const headerEnd = buffer.indexOf('\r\n\r\n');
      if (headerEnd === -1) return;

      const header = buffer.slice(0, headerEnd);
      const lengthMatch = header.match(/Content-Length:\s*(\d+)/i);
      if (!lengthMatch) return;

      const contentLength = parseInt(lengthMatch[1]);
      const bodyStart = headerEnd + 4;
      const bodyBytes = Buffer.byteLength(buffer.slice(bodyStart));
      if (bodyBytes < contentLength) return;

      sock.off('data', onData);
      sock.off('error', onError);

      try {
        const json = JSON.parse(buffer.slice(bodyStart, bodyStart + contentLength));
        if (json.error) reject(new Error(json.error.message));
        else resolve(json.result);
      } catch (parseError) {
        reject(parseError);
      }
    }

    function onError (error) {
      sock.off('data', onData);
      reject(error);
    }
  }), 120000, 'RPC request timed out after 120s');
}

function withTimeout (promise, ms, message) {
  return new Promise((resolve, reject) => {
    const timer = setTimeout(() => {
      server.kill();
      reject(new Error(message));
    }, ms);
    promise.then(
      (value) => { clearTimeout(timer); resolve(value); },
      (error) => { clearTimeout(timer); reject(error); },
    );
  });
}
