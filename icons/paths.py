import json,re,pathlib
p=pathlib.Path(__file__).parent
data=json.loads((p/'icons.json').read_text())
out=['// Generated from icons/icons.json by icons/paths.py','use super::*;','pub enum Glyph{'+','.join(i['name'].title() for i in data['icons'])+'}', 'pub unsafe fn icon(c:P,g:Glyph,x:f64,y:f64,k:Color){cairo_save(c);cairo_translate(c,x-12.,y-12.);ink(c,k,1.);cairo_new_path(c);cairo_set_line_cap(c,1);cairo_set_line_join(c,1);cairo_set_line_width(c,1.75);match g{']
for i in data['icons']:
 out.append('Glyph::'+i['name'].title()+'=>{')
 for sh in i['shapes']:
  if sh['type']=='circle':
   out.append('cairo_new_sub_path(c);cairo_arc(c,12.,12.,4.2,0.,std::f64::consts::TAU);')
   continue
  for op,v in re.findall('([MLCZ])([^MLCZ]*)',sh['d']):
   args=''.join(','+str(float(n)) for n in v.split())
   out.append('cairo_'+dict(M='move_to',L='line_to',C='curve_to',Z='close_path')[op]+'(c'+args+');')
 out.append('}')
out.append('}cairo_stroke(c);cairo_restore(c);}')
(p.parent/'src/icons.rs').write_text('\n'.join(out))
