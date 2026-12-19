// Boots the old Worker the way lumilink-be's contract globalSetup does, then stays up.
// WHY: the parity run needs the old backend on a fixed port with its local D1 and its fixed
// test secrets (JWT_SECRET=contract-test-secret, WORKER_SERVICE_TOKEN=contract-test-worker-service-token).
// Run from a lumilink-be checkout after `pnpm install` and `pnpm exec prisma generate`:
//   LUMILINK_BE=/path/to/lumilink-be pnpm exec tsx /path/to/boot-old-worker.ts
// First run applies ~170 migrations (about 3 minutes); later runs reuse the cached D1.

async function main() {
  const repoRoot = process.env.LUMILINK_BE;
  if (!repoRoot) throw new Error("set LUMILINK_BE to the lumilink-be checkout");
  const setup = `${repoRoot}/tests/contract/setup`;
  const { createLocalD1 } = await import(`${setup}/local-d1`);
  const { startLocalWorker } = await import(`${setup}/local-worker`);
  const { seedContractDatabase } = await import(`${setup}/seed`);

  const started = Date.now();
  const persistDir = createLocalD1(repoRoot);
  console.log(`D1 ready in ${Math.round((Date.now() - started) / 1000)}s at ${persistDir}`);
  const worker = await startLocalWorker(repoRoot, persistDir, { port: 8787 });
  await seedContractDatabase(worker.baseUrl);
  console.log(`READY ${worker.baseUrl} after ${Math.round((Date.now() - started) / 1000)}s`);
  setInterval(() => {}, 1 << 30);
}

main().catch(e => {
  console.error(e);
  process.exit(1);
});
