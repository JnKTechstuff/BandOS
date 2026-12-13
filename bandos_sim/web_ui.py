"""Minimal browser frontend for the same simulator menu API used by plugins."""

PAGE = """<!doctype html>
<html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width">
<title>BandOS Simulator</title>
<style>
body{font:16px system-ui,sans-serif;background:#081b30;color:#eaf5ff;margin:0}
main{max-width:680px;margin:4rem auto;padding:1.5rem}
h1{color:#74b9ff}button{display:block;width:100%;text-align:left;margin:.5rem 0;
padding:1rem;border:1px solid #386387;border-radius:10px;background:#123453;color:inherit;
font:inherit;cursor:pointer}button:hover,button:focus{border-color:#49a4ff;background:#19466e}
pre{white-space:pre-wrap;background:#102a44;padding:1rem;border-radius:10px}
#error{color:#ffb4a8}small{color:#aad0ec}
</style><main><h1>BandOS Simulator</h1><small id="path"></small>
<h2 id="title"></h2><div id="items"></div><pre id="detail"></pre>
<p id="error" role="alert"></p></main>
<script>
async function command(name,args={}){
  const response=await fetch('/',{method:'POST',headers:{'Content-Type':'application/json'},
    body:JSON.stringify({command:name,args})});
  const body=await response.json();
  if(!response.ok)throw new Error(body.error||'Request failed');
  return body;
}
function render(view){
  document.getElementById('path').textContent=view.path.join(' / ');
  document.getElementById('title').textContent=view.title;
  document.getElementById('detail').textContent=JSON.stringify(view.detail,null,2);
  const items=document.getElementById('items'); items.replaceChildren();
  if(view.path.length>1){const back=document.createElement('button'); back.textContent='← Back';
    back.onclick=()=>act('back');items.append(back)}
  for(const item of view.items){const button=document.createElement('button');
    button.textContent=item.label;button.onclick=()=>act('navigate',{item_id:item.id});
    items.append(button)}
}
async function act(name,args){try{document.getElementById('error').textContent='';
  render(await command(name,args))}catch(error){document.getElementById('error').textContent=error.message}}
act('menu');
</script></html>"""
