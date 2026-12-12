"""Finite task-owned direct Blender CLI; each invocation/output is immutable."""
from pathlib import Path
import argparse, hashlib, json, os, subprocess, time
ROOT=Path(__file__).resolve().parent
BLENDER=Path(r'D:/Program Files/Blender/blender.exe')
SCRIPT=ROOT/'repair_cutaway_grouping_v4.py'
OLD=ROOT.parent/'refinement_v2'
def pin(p):
    b=Path(p).read_bytes();return {'path':str(p),'bytes':len(b),'sha256':hashlib.sha256(b).hexdigest()}
def blender_processes():
    r=subprocess.run(['powershell.exe','-NoProfile','-NonInteractive','-Command',"@(Get-CimInstance Win32_Process | Where-Object { $_.Name -ieq 'blender.exe' } | Select-Object ProcessId,CommandLine) | ConvertTo-Json -Compress"],capture_output=True,text=True,timeout=30)
    assert r.returncode==0
    return json.loads(r.stdout) if r.stdout.strip() else []
def main():
    ap=argparse.ArgumentParser();ap.add_argument('mode',choices=['build','audit','render_floor1_cardinal','render_floor1_quarter','render_floor2_cardinal','render_floor2_quarter']);a=ap.parse_args();out=ROOT/('direct_'+a.mode+'_v4');assert not out.exists();assert not blender_processes(),'Unexpected Blender concurrency'
    sources=[SCRIPT,Path(__file__),OLD/'sihai_inn_live_v2.blend',OLD/'sihai_inn_live_v2.glb',OLD/'source_binding.json',OLD/'export_contract.expected.v2.json'];before=[pin(p) for p in sources];blend=OLD/'sihai_inn_live_v2.blend' if a.mode=='build' else ROOT/'sihai_inn_live_v3.blend'
    if a.mode!='build':before.append(pin(blend));before.append(pin(ROOT/'sihai_inn_live_v3.glb'))
    out.mkdir();env=os.environ.copy()
    for key,name in [('BLENDER_USER_CONFIG','config'),('BLENDER_USER_SCRIPTS','scripts'),('BLENDER_USER_EXTENSIONS','extensions')]:p=out/name;p.mkdir();env[key]=str(p)
    command=[str(BLENDER),'--background','--factory-startup','--disable-autoexec',str(blend),'--python',str(SCRIPT)]
    # runpy globals select one bounded action without changing immutable source.
    command[-2:]=['--python-expr',"import runpy;runpy.run_path("+repr(str(SCRIPT))+",init_globals={'MODE':"+repr(a.mode)+"},run_name='__main__')"]
    started=time.monotonic();timed_out=False
    with (out/'stdout.log').open('w',encoding='utf-8') as stdout,(out/'stderr.log').open('w',encoding='utf-8') as stderr:
        proc=subprocess.Popen(command,stdout=stdout,stderr=stderr,stdin=subprocess.DEVNULL,env=env,creationflags=subprocess.CREATE_NO_WINDOW)
        (out/'running.json').write_text(json.dumps({'pid':proc.pid,'command':command}),encoding='utf-8');print(json.dumps({'pid':proc.pid,'mode':a.mode}),flush=True)
        try:code=proc.wait(timeout=600)
        except subprocess.TimeoutExpired:timed_out=True;proc.kill();code=proc.wait(timeout=15)
    log=(out/'stdout.log').read_text(encoding='utf-8',errors='replace')+(out/'stderr.log').read_text(encoding='utf-8',errors='replace');unchanged=all(pin(r['path'])==r for r in before);remaining=blender_processes();passed=code==0 and not timed_out and unchanged and not remaining and 'JH_RESULT ' in log and 'Traceback (most recent call last)' not in log
    receipt={'status':'PASS_DIRECT_BLENDER_CLI_CLOSED' if passed else 'FAIL_RETAINED','mode':a.mode,'method':'EXPLICITLY_AUTHORIZED_DIRECT_INSTALLED_BLENDER_CLI_NOT_MCP','producer':pin(__file__),'script':pin(SCRIPT),'engine':pin(BLENDER),'frozen_inputs':before,'all_frozen_inputs_unchanged':unchanged,'command':command,'pid':proc.pid,'closed':True,'exit_code':code,'timed_out':timed_out,'seconds':round(time.monotonic()-started,3),'stdout':pin(out/'stdout.log'),'stderr':pin(out/'stderr.log'),'remaining_blender_processes':remaining,'godot_executed':False}
    (out/'receipt.json').write_text(json.dumps(receipt,ensure_ascii=False,indent=2),encoding='utf-8');print(json.dumps({'status':receipt['status'],'receipt':str(out/'receipt.json')}),flush=True)
    return 0 if passed else 1
if __name__=='__main__':raise SystemExit(main())
