"""Private-bus fixture. Never connects to the real system bus or HID devices."""
import os
import sys
from pathlib import Path
from gi.repository import Gio, GLib
assert os.environ.get('ZEROKEY_MOCK_DBUS') == '1'
assert os.environ['DBUS_SYSTEM_BUS_ADDRESS'] != os.environ['DBUS_SESSION_BUS_ADDRESS']
ROOT='/org/freedesktop/ratbag1'
node='hidraw0'
DEV=f'{ROOT}/device/{node}'
P=[f'{ROOT}/profile/{node}/p{i}' for i in range(2)]
R=[[f'{ROOT}/resolution/{node}/p{i}/r{j}' for j in range(2)] for i in range(2)]
B=[[f'{ROOT}/button/{node}/p{i}/b{j}' for j in range(5)] for i in range(2)]
objects={}
def add(path,kind,values): objects[path]=(kind,{k:GLib.Variant(signature,value) for k,(signature,value) in values.items()})
add(ROOT,'Manager',{'APIVersion':('i',2),'Devices':('ao',[DEV])})
add(DEV,'Device',{'Model':('s','usb:046d:c094:0'),'Name':('s','ZeroKey private-bus fixture'),'Profiles':('ao',P)})
for i,p in enumerate(P):
 add(p,'Profile',{'Index':('u',i),'Name':('s',''),'IsActive':('b',i==0),'Disabled':('b',i!=0),'IsDirty':('b',False),'Capabilities':('au',[102]),'ReportRate':('u',1000),'ReportRates':('au',[125,250,500,1000]),'Resolutions':('ao',R[i]),'Buttons':('ao',B[i])})
 for j,r in enumerate(R[i]): add(r,'Resolution',{'Index':('u',j),'Resolution':('v',GLib.Variant('u',[400,800][j])),'Resolutions':('au',[400,800,1600]),'IsActive':('b',j==1),'IsDisabled':('b',False)})
 for j,b in enumerate(B[i]): add(b,'Button',{'Index':('u',j),'ActionTypes':('au',[0,1,2,3,4]),'Mapping':('(uv)',(4,GLib.Variant('a(uu)',[(1,42),(3,50),(1,33)])) if j==3 else (1,GLib.Variant('u',j+1)))})
saved={path:values.copy() for path,(_,values) in objects.items()}
fail_next=False
ignore_next=False
conn=Gio.bus_get_sync(Gio.BusType.SESSION,None)
conn.call_sync('org.freedesktop.DBus','/org/freedesktop/DBus','org.freedesktop.DBus','RequestName',GLib.Variant('(su)',('org.freedesktop.ratbag1',0)),None,Gio.DBusCallFlags.NONE,-1,None)
def get_prop(c,sender,path,iface,name): return objects[path][1][name]
def set_prop(c,sender,path,iface,name,value):
 objects[path][1][name]=value
 profile=next((p for i,p in enumerate(P) if path==p or path in R[i]+B[i]),None)
 if profile:objects[profile][1]['IsDirty']=GLib.Variant('b',True)
 return True
def method(c,sender,path,iface,name,parameters,invocation):
 global saved,fail_next,ignore_next
 if iface=='org.zerokey.MockControl':
  if name=='SetModel':
   objects[DEV][1]['Model']=GLib.Variant('s',parameters.unpack()[0]);invocation.return_value(GLib.Variant('()',()));return
  fail_next=name=='FailNext';ignore_next=name=='IgnoreNext';invocation.return_value(GLib.Variant('()',()));return
 if name=='SetActive':
  group=P if path in P else next(group for group in R if path in group)
  for item in group:objects[item][1]['IsActive']=GLib.Variant('b',item==path)
 if name=='Commit':
  if ignore_next:
   for item,props in saved.items():objects[item][1].update(props)
   ignore_next=False
  elif fail_next:
   for item,props in saved.items():objects[item][1].update(props)
   fail_next=False
   c.emit_signal(None,DEV,'org.freedesktop.ratbag1.Device','Resync',None)
  else:
   for p in P:objects[p][1]['IsDirty']=GLib.Variant('b',False)
   saved={item:props.copy() for item,(_,props) in objects.items()}
 invocation.return_value(GLib.Variant('(u)',(0,)))
for path,(kind,values) in objects.items():
 props=''.join(f'<property name="{name}" type="{value.get_type_string()}" access="readwrite"/>' for name,value in values.items())
 methods='<method name="Commit"><arg type="u" direction="out"/></method><signal name="Resync"/>' if kind=='Device' else '<method name="SetActive"><arg type="u" direction="out"/></method>' if kind in ('Profile','Resolution') else ''
 info=Gio.DBusNodeInfo.new_for_xml(f'<node><interface name="org.freedesktop.ratbag1.{kind}">{props}{methods}</interface></node>')
 conn.register_object(path,info.interfaces[0],method,get_prop,set_prop)
info=Gio.DBusNodeInfo.new_for_xml('<node><interface name="org.zerokey.MockControl"><method name="SetModel"><arg type="s" direction="in"/></method><method name="FailNext"/><method name="IgnoreNext"/></interface></node>')
conn.register_object(ROOT,info.interfaces[0],method,None,None)
Path(sys.argv[1]).write_text('ready')
GLib.MainLoop().run()
