"""Run with Python, Pillow and psutil after cargo test --release. No cloud or microphone."""
import ctypes as c,os,time,subprocess,psutil,wave,json
from PIL import ImageGrab
from pathlib import Path
u=c.windll.user32
def wait(n=.09):time.sleep(n)
def control(id):return u.GetDlgItem(h,id)
def click(id):
 b=control(id);assert b and u.IsWindowVisible(b) and u.IsWindowEnabled(b),(id,visible())
 u.SendMessageW(b,245,0,0);wait()
def visible():return [i for i in range(1,206) if u.IsWindowVisible(control(i))]
def settext(id,text):u.SendMessageW(control(id),12,0,text);wait()
def get(id):
 b=c.create_unicode_buffer(200000);u.SendMessageW(control(id),13,len(b),b);return b.value
def snap(n):
 wait(.27);ImageGrab.grab(window=h).save(folder/(n+'.png'))
def stats(n):
 p=psutil.Process(a.pid);m=p.memory_info();print(n,round(m.private/1048576,2),round(m.rss/1048576,2),len(p.children()),flush=True)
def resize(x,y):
 u.SetWindowPos(h,0,4,4,x,y,4);wait(.16)
def key(id,k):
 u.PostMessageW(control(id),256,k,1);u.PostMessageW(control(id),257,k,1);wait()
def select(a,b):
 u.SendMessageW(control(201),177,a,b);wait()
def replace(text):
 u.SendMessageW(control(201),194,1,text);wait()
def text():return get(201).replace('\r\n','\n')
root=Path(__file__).resolve().parents[1]
folder=root/'target'/'svara-fixture-ui';folder.mkdir(exist_ok=True)
data=folder/str(time.time_ns());data.mkdir()
clip=folder/'Anaya.wav'
with wave.open(str(clip),'wb')as f:
 f.setparams((1,2,16000,0,'NONE','NONE'));f.writeframes(bytes(32000))
exe=max((root/'target/release/deps').glob('svara-*.exe'),key=lambda f:f.stat().st_mtime)
assert not u.FindWindowW('SvaraFixture06','Svara'),'Another test is running'
a=subprocess.Popen([str(exe),'--ignored','fixtures::desktop','--nocapture'],env=dict(os.environ,SVARA_UI_TEST='1',SVARA_WAV=str(clip),LOCALAPPDATA=str(data)))
try:
 wait(.65);h=u.FindWindowW('SvaraFixture06','Svara');assert h
 assert 202 in visible() and 87 in visible()
 snap('setup');settext(202,'fixture-only');click(30);wait(.4)
 assert 88 in visible();click(88);key(88,68);wait(.2)
 assert json.loads((data/'Svara/native.json').read_bytes())['binding']==68
 click(88);key(88,32);wait(.2)
 assert json.loads((data/'Svara/native.json').read_bytes())['binding']==32
 click(10);print('PASS: setup, shortcut change and reset',flush=True)
 def press(id):u.SendMessageW(h,0x8151,id,0)
 typed=data/'typing.json'
 hud=u.FindWindowW('SvaraFixture06','Svara Preview')
 press(2);wait(.05);press(2);wait(.52)
 assert u.IsWindowVisible(hud) and not typed.exists()
 live=ImageGrab.grab(window=hud);assert live.size==(96,30);live.save(folder/'headset.png')
 press(2);wait(.38)
 assert json.loads(typed.read_bytes())==[text(),True] and 'Ananya' in text()
 typed.unlink();wait(.8)
 press(2);wait(.34);press(3);wait(.52)
 assert not u.IsWindowVisible(hud) and not typed.exists()
 press(1);wait(.5);press(1);wait(.39)
 assert json.loads(typed.read_bytes())==[text(),False]
 typed.unlink();wait(.82)
 press(1);wait(.5);u.SendMessageW(hud,514,0,48+(15<<16));wait(.39)
 assert json.loads(typed.read_bytes())==[text(),False]
 wait(.82);click(78);click(83)
 print('PASS: duplicate suppressed, second press finishes, Escape cancels, keyboard types',flush=True)
 stats('Empty');snap('empty');click(11);click(40);click(10)
 click(25);snap('language');click(63);click(66);click(20);wait(1.1);snap('listening')
 wait(3.5);snap('silence');click(20);wait(.22);snap('writing');wait(.6)
 assert 'Ananya' in text() and 'Do not' in text()
 click(28);assert 'mat bhejna' in text();click(28);assert 'Please send' in text()
 name=text().index('Ananya');select(name,name+6);snap('selection');replace('Anaya');snap('remember')
 assert 'Anaya' in text();click(48);click(78);click(29);assert 'Ananya' in text()
 click(12);settext(205,'Anaya');click(50);assert get(203)=='Anaya';snap('dictionary')
 click(82);settext(203,'फ़ाइल');settext(204,'फाइल');click(38);settext(205,'फ़ाइल');click(50);click(39)
 click(11);snap('history');click(44);snap('hidden');click(44);click(50)
 click(25);click(62);click(67);wait(.55);snap('compare');click(68)
 click(25);click(61);click(66);
 t="Kal 5 baje Anaya ko project file bhej dena. Please include the revised budget, the latest design notes and a short summary of what changed.\r\n\r\nअभी client को file मत भेजना। I want to review the final figures first. If anything looks unclear, please call me before the meeting tomorrow morning at home."
 settext(201,t);assert len(text().split())==53
 resize(1366,768);snap('draft');resize(1920,1080);snap('wide');resize(960,640);snap('small')
 old=text();selection='client';i=old.index(selection);select(i,i+len(selection));click(26);wait(.55);snap('comparison');click(69);assert text()==old.replace('client','Please review this request.\nclient');click(78);click(29);assert text()==old
 select(0,0);click(22);settext(201,'New typing');wait(.55);click(69);assert text()=='New typing'
 settext(201,'Safe draft');click(78);click(79);snap('import');wait(1.1);print('import',text(),visible(),flush=True);assert 'Imported' in text()
 click(78);click(84);assert text()=='Safe draft'
 click(13);click(72);click(45);click(46);click(10);settext(201,t);snap('dark')
 settext(201,'2,000 words '*1000);snap('long');stats('2000 words')
 click(78);click(83);click(20);wait(.4);click(99);wait(.4);assert not text()
 click(14);snap('guide');click(13);click(70);click(34);click(35);click(33);click(36);snap('settings')
 click(37);wait(.4);hud=u.FindWindowW('SvaraFixture06','Svara Preview');assert u.IsWindowVisible(hud)
 preview=ImageGrab.grab(window=hud);assert preview.size==(96,30);preview.save(folder/'hud.png')
 u.PostMessageW(hud,514,0,48+(15<<16));wait(.4);assert not u.IsWindowVisible(hud)
 click(10);click(20);wait(.4);click(20);wait(.8);assert 'Anaya' in text();click(28);assert 'Ananya' in text();click(28)
 resize(800,640);snap('narrow');click(80);snap('menu');click(10)
 settext(201,'fail-fixture');click(22);wait(.55);assert 75 in visible();click(75);wait(.55);snap('error')
 click(89);click(25);key(65,27);assert 201 in visible()
 key(201,9);wait();click(78);click(73);snap('privacy');click(68)
 resize(1366,768);click(25);click(64);click(65);click(66);click(78);click(83);click(20);wait(.32);click(20);wait(.81);assert 'कल' in text()
 click(13);click(71);assert 87 in visible();snap('cloud');resize(800,640);snap('cloud-small');click(80);click(10);click(25);click(60);click(66)
 resize(1366,768)
 click(11);click(10);click(78);click(83);settext(201,'Keyboard test');key(201,9);key(201,27);stats('Final');print('PASS',flush=True)
finally:
 if a.poll() is None:a.terminate()
