import {readFileSync} from 'node:fs';
const root = new URL('../', import.meta.url);
const read = path => readFileSync(new URL(path, root), 'utf8');
const app = JSON.parse(read('package.json')).version;
const tauri = JSON.parse(read('src-tauri/tauri.conf.json')).version;
const cargo = read('src-tauri/Cargo.toml').split('[package]')[1]?.split(/\n\[/)[0].match(/^version\s*=\s*"([^"]+)"/m)?.[1];
const npmLock = JSON.parse(read('package-lock.json'));
const cargoLock = read('src-tauri/Cargo.lock').match(/\[\[package\]\]\nname = "zerokey"\nversion = "([^"]+)"/)?.[1];
if (![tauri, cargo, npmLock.version, npmLock.packages[''].version, cargoLock].every(value => value === app)) {
  throw new Error('Versions disagree across npm, Cargo, lockfiles and Tauri. Update all before releasing.');
}
const ref = process.env.GITHUB_REF ?? '';
if (ref.startsWith('refs/tags/v') && ref !== `refs/tags/v${app}`) {
  throw new Error(`Release tag ${ref} does not match application version ${app}.`);
}
console.log(`ZeroKey ${app}: package versions${ref.startsWith('refs/tags/') ? ' and release tag' : ''} agree.`);
