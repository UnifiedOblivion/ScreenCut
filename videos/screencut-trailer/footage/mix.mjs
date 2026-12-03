import {execFileSync} from 'node:child_process';
import os from 'node:os';
import path from 'node:path';
import {fileURLToPath} from 'node:url';
import {main,reels} from './voice.mjs';
// The score and Foley come from the Vellum v5.3 trailer folder: pass it as the first argument,
// or keep the sibling-project default under the user's profile.
const reference=process.argv[2]??path.join(os.homedir(),'.t3/projects/vellum/videos/vellum-trailer-v5.3');
execFileSync('py',['-3.14',fileURLToPath(new URL('mix.py',import.meta.url)),reference,JSON.stringify({main,reels})],{stdio:'inherit'});
