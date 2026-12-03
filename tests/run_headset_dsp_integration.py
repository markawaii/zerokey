#!/usr/bin/env python3
"""Exercise actual DSP on a private, silent null sink. Never route to hardware."""
import array,json,math,os,select,signal,subprocess,tempfile,time,wave
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
ENV={**os.environ,'LC_ALL':'C.UTF-8'}
def run(args):
 return subprocess.check_output(args,text=True,env=ENV,stderr=subprocess.PIPE,timeout=8).strip()
def listing(kind):return json.loads(run(['pactl','-f','json','list',kind]))
def receive(proc):
 if not select.select([proc.stdout],[],[],25)[0]:raise RuntimeError('DSP harness did not respond')
 line=proc.stdout.readline()
 if not line:raise RuntimeError('DSP harness stopped')
 return json.loads(line)
def request(proc,change):
 proc.stdin.write(json.dumps(change)+'\n');proc.stdin.flush();result=receive(proc)
 if result.get('error'):raise RuntimeError(result['error'])
 return result
def stop(proc):
 if proc and proc.poll() is None:
  try:proc.stdin.write('quit\n');proc.stdin.flush();proc.wait(timeout=10)
  except (BrokenPipeError,subprocess.TimeoutExpired):proc.kill();proc.wait()
def record(name,path):
 proc=subprocess.Popen(['pw-record','--target',name,'--properties','{ stream.capture.sink = true }','--rate','48000','--channels','2','--format','s16','--container','wav','--sample-count','60000',str(path)],env=ENV,stdout=subprocess.DEVNULL,stderr=subprocess.PIPE)
 try:
  _,error=proc.communicate(timeout=6)
  if proc.returncode and error:raise RuntimeError(error.decode())
 except BaseException:proc.kill();proc.wait();raise
 with wave.open(str(path),'rb') as wav:
  assert wav.getnchannels()==2 and wav.getsampwidth()==2
  assert wav.getnframes()>=48000,('Incomplete capture',proc.returncode,wav.getnframes())
  values=array.array('h',wav.readframes(wav.getnframes()))
 values=values[12000:-12000]
 assert len(values)>20000,'Not enough captured audio'
 return [math.sqrt(sum(v*v for v in values[ch::2])/len(values[ch::2]))/32768 for ch in range(2)]
def main():
 subprocess.run(['cargo','build','--manifest-path','src-tauri/Cargo.toml','--example','headset_dsp_fixture','--no-default-features','--locked'],cwd=ROOT,check=True)
 name='zerokey.fixture.'+str(os.getpid());port=f'/devices/zerokey-fixture-{os.getpid()}/usb/1-2'
 default=run(['pactl','get-default-sink'])
 untouched={str(s['properties'].get('object.serial')):s['sink'] for s in listing('sink-inputs')}
 module=run(['pactl','load-module','module-null-sink','sink_name='+name,'channels=2','channel_map=front-left,front-right',f'sink_properties=device.vendor.id=0x0951 device.product.id=0x16ea sysfs.path={port}/1-2:1.0/sound/card0 priority.session=0'])
 proc=player=None
 try:
  with tempfile.TemporaryDirectory(prefix='zerokey-dsp-test-') as directory:
   root=Path(directory);tone=root/'tone.wav'
   period=b''.join(int(0.2*32767*math.sin(2*math.pi*1000*i/48000)).to_bytes(2,'little',signed=True)*2 for i in range(48000))
   with wave.open(str(tone),'wb') as wav:wav.setnchannels(2);wav.setsampwidth(2);wav.setframerate(48000);wav.writeframes(period*60)
   env={**ENV,'ZEROKEY_DSP_FIXTURE_ID':'cloud-flight-s:/sys'+port+'/1-2:1.5','ZEROKEY_DSP_FIXTURE_OUTPUT':name,'ZEROKEY_DSP_FIXTURE_ROOT':directory}
   binary=ROOT/'src-tauri/target/debug/examples/headset_dsp_fixture'
   def launch():
    process=subprocess.Popen([str(binary)],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True,env=env)
    hello=receive(process);assert hello['ready'];return process,hello['endpoint']
   proc,endpoint=launch()
   player=subprocess.Popen(['pw-play','--target',name,str(tone)],env=ENV,stdout=subprocess.DEVNULL,stderr=subprocess.PIPE)
   time.sleep(.3);baseline=record(name,root/'before.wav');assert all(.10<r<.18 for r in baseline),baseline
   state=request(proc,{'kind':'enable','enabled':True,'endpoint':endpoint});assert state['enabled']
   state=request(proc,{'kind':'config','config':{'balance':-50,'bands':[0,0,-6,0,0,0]}});assert state['config']['balance']==-50
   time.sleep(.2);filtered=record(name,root/'filtered.wav');ratios=[a/b for a,b in zip(filtered,baseline)]
   assert .42<ratios[0]<.58 and .18<ratios[1]<.32,(baseline,filtered,ratios)
   state=request(proc,{'kind':'save_profile','name':'Fixture sound'});profile=state['selected_profile'];assert profile.startswith('custom-')
   request(proc,{'kind':'load_profile','profile':'flat'});state=request(proc,{'kind':'load_profile','profile':profile});assert state['config']['balance']==-50
   state=request(proc,{'kind':'enable','enabled':False});assert not state['enabled']
   restored=record(name,root/'restored.wav');assert all(.93<a/b<1.07 for a,b in zip(restored,baseline)),(baseline,restored)
   stop(proc);proc=None
   player.send_signal(signal.SIGINT);player.wait(timeout=3);player=None
   # Restart reads saved profiles, but never silently re-enables processing.
   proc,endpoint=launch();state=request(proc,{'kind':'load_profile','profile':profile});assert state['config']['balance']==-50 and not state['enabled']
   request(proc,{'kind':'enable','enabled':True,'endpoint':endpoint});pid=proc.pid
   proc.kill();proc.wait();proc=None
   deadline=time.monotonic()+5
   while any(s['name'].startswith(f'zerokey.headset.{pid}-') for s in listing('sinks')):
    if time.monotonic()>deadline:raise AssertionError('Orphan DSP sink after host crash')
    time.sleep(.1)
   assert run(['pactl','get-default-sink'])==default,'Default output changed'
   for stream in listing('sink-inputs'):
    key=str(stream['properties'].get('object.serial'))
    if key in untouched:assert stream['sink']==untouched[key],'Unrelated stream changed output'
   print(json.dumps({'baseline_rms':baseline,'filtered_rms':filtered,'filtered_ratio':ratios,'restored_rms':restored,'profiles':'persisted','crash_cleanup':'passed','unrelated_audio':'unchanged'},indent=2))
 finally:
  stop(proc)
  if player and player.poll() is None:player.terminate();player.wait(timeout=3)
  run(['pactl','unload-module',module])
if __name__=='__main__':main()
