from pathlib import Path
import base64,secrets
root=Path(__file__).resolve().parents[1]
for path in ['storage/app','storage/logs']:(root/path).mkdir(parents=True,exist_ok=True)
env=root/'.env'
if not env.exists():
 text=(root/'.env.example').read_text(encoding='utf-8')
 text=text.replace('APP_KEY=\n','APP_KEY=base64:'+base64.b64encode(secrets.token_bytes(32)).decode()+'\n')
 env.write_text(text,encoding='utf-8')
print('Local setup ready. Run cargo run -- migrate, then cargo run.')
print('The local course bearer token defaults to local-course-token. Change it for a private environment.')
print('Offline tests do not require provider credentials; configure live models privately in .env.')
