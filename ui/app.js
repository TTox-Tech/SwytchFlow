'use strict';
const byId = id => document.getElementById(id);
const view = byId('view'), spaces = byId('spaces'), errorBox = byId('alert');
let state = {}, page = 'Overview', waiting = false, next, names = [];
const node = (parent, tag, text, cls) => {
  const el = document.createElement(tag);
  if (text != null) el.textContent = text;
  if (cls) el.className = cls;
  parent.append(el);
  return el;
};
const box = (parent, cls='panel') => node(parent,'div',null,cls);
function button(parent, title, fn, primary=false) {
  const b = node(parent,'button',title,primary?'primary':'');
  if (fn) { b.type='button'; b.onclick=fn; }
  return b;
}
function list(parent, items) {
  const dl=node(parent,'dl');
  for (const [key,value] of Object.entries(items)) {
    const row=box(dl,'detail');
    node(row,'dt',key);
    node(row,'dd',value);
  }
}
function send(op, data={}, dest=page) {
  if (waiting) return;
  waiting=true;
  next=dest;
  document.body.inert=true;
  window.webkit.messageHandlers.workspace.postMessage(JSON.stringify({op,workspace:state.workspace,...data}));
}
function receive(result) {
  document.body.inert=false;
  waiting=false;
  if (!result) {
    errorBox.hidden=false;
    errorBox.textContent='Could not save or load. Check the fields, duplicate names and account aliases. Reload if the workspace changed. ';
    button(errorBox,'Reload',()=>send('list',{},state.workspace));
    return;
  }
  if (result.names) {
    names=result.names;
    const workspace=names.includes(next)?next:names[0];
    if (workspace) return send('open',{workspace},'Overview');
    return show('New workspace');
  }
  state=result;
  if (!names.includes(state.workspace)) names.push(state.workspace);
  show(next);
}
function show(dest) {
  page=dest;
  errorBox.hidden=true;
  spaces.replaceChildren();
  for (const name of names) spaces.add(new Option(name,name,false,name===state.workspace));
  spaces.disabled=!names.length;
  byId('add').disabled=page==='New workspace';
  for(const b of document.querySelectorAll('nav button')) {
    b.disabled=!state.workspace;
    if(b.dataset.page===page) b.setAttribute('aria-current','page');
    else b.removeAttribute('aria-current');
  }
  byId('crumb').textContent=(state.workspace||'Setup')+'   /   '+page;
  view.replaceChildren();
  if(page!=='Overview') node(view,'h1',page);
  const [locale,currency,zone,hours]=(state.settings||'').split(' ');
  const identity=state.plan?.identity;
  const reviewed=state.expired?'Expired':state.decision===true?'Approved':state.decision===false?'Declined':identity?'Review needed':'Draft only';
  if(page==='Overview') {
    view.append(byId('intro').content.cloneNode(true));
    const svg=view.querySelector('svg');
    for(let i=0;i<39;i++) {
      const path=document.createElementNS('http://www.w3.org/2000/svg','path');
      path.setAttribute('d',`M-10 ${80+i*3} C130 ${-100+i*6} 184 ${290-i*2} 310 ${90-i*2.4} S450 ${40+i*6} 500 ${30+i*2}`);
      path.setAttribute('fill','none');
      path.setAttribute('stroke',i%5?'#d7822c':'#ffd299');
      path.setAttribute('stroke-width','.9');
      svg.append(path);
    }
    view.querySelector('h1').textContent=state.workspace;
    view.querySelector('p').textContent=identity?'Working as '+identity.brand:'Select a brand to review your workspace.';
    const grid=box(view,'grid');
    let card=box(grid), row=box(card,'row');
    node(row,'h2','Business settings');
    button(row,'Edit',()=>show('Preferences'));
    list(card,{'Language':locale,'Currency':currency,'Time zone':zone,'Business hours':hours});
    card=box(grid); row=box(card,'row');
    node(row,'h2','Active brand');
    button(row,'Manage',()=>show('Brands'));
    list(card,{'Identity':identity?.brand||'Unassigned','Account':identity?.alias||'Unassigned','Live contacts':state.count,'Local review':reviewed});
    card=box(view); row=box(card,'row');
    const copy=box(row,'copy');
    node(copy,'h2',identity?'Contact layout':'Add your first brand');
    node(copy,'p',identity?(state.decision===true?'Approved':'Draft')+' · '+state.plan.fields.join('   ·   '):'Keep business identities separate.');
    button(row,identity?'Review layout':'Manage brands',()=>show(identity?'Contact layout':'Brands'),true);
  } else if(page==='New workspace'||page==='Preferences') {
    const create=page==='New workspace';
    node(view,'p','Choose your local business settings. No connected accounts are required.');
    const form=node(view,'form',null,'panel');
    if(create) field(form,'Workspace name','workspace');
    const grid=box(form,'grid');
    const add=(title,key,opts,val)=>field(grid,title,key,opts,create?'':val);
    add('Language','locale',['en-IN','hi-IN','en-US'],locale);
    add('Currency','currency',['INR','USD'],currency);
    add('Time zone','zone',['Asia/Kolkata','UTC','America/New_York'],zone);
    const times=hours?.split('-')||[];
    add('Opening time · HH:MM','start',null,times[0]);
    add('Closing time · HH:MM','end',null,times[1]);
    const row=box(form,'row');
    button(row,create?'Create workspace':'Save preferences',null,true);
    if(state.workspace) button(row,'Cancel',()=>show('Overview'));
    submit(form,data=>{
      for(const k of ['start','end']) {
        if(!/^([01]\d|2[0-3]):[0-5]\d$|^24:00$/.test(data[k])) return fail('Enter a time in 24-hour format, for example 09:00.');
        const [h,m]=data[k].split(':').map(Number);
        data[k]=60*h+m;
      }
      if(data.end<=data.start) return fail('Closing time must be after opening time.');
      if(!create) data.rev=state.rev;
      send(create?'create':'edit',data,'Overview');
    });
  } else if(page==='Brands') {
    node(view,'p','Switching brands requires a new review, even when you switch back.');
    for(const brand of state.brands) {
      const row=box(view,'panel row space');
      node(row,'h2',brand);
      if(brand===identity?.brand) {
        node(row,'span','Active','tag');
        button(row,'Edit identity',()=>show('Edit identity'));
      }
      else button(row,'Select '+brand,()=>send('select',{brand,rev:state.rev},'Contact layout'));
    }
    const form=node(view,'form',null,'panel');
    node(form,'h2','Add brand');
    const grid=box(form,'grid');
    field(grid,'Brand name','brand');
    field(grid,'Business email','email').type='email';
    field(grid,'Branch address','address');
    field(grid,'Account alias','alias');
    button(form,'Add brand',null,true);
    submit(form,data=>send('brand',data));
  } else if(page==='Edit identity') {
    node(view,'p','Saving changes to '+identity.brand+' requires a new review.');
    const form=node(view,'form',null,'panel');
    const grid=box(form,'grid');
    field(grid,'Business email','email',null,identity.email).type='email';
    field(grid,'Branch address','address',null,identity.address);
    field(grid,'Account alias','alias',null,identity.alias);
    const row=box(form,'row');
    button(row,'Save identity',null,true);
    button(row,'Cancel',()=>show('Brands'));
    submit(form,data=>send('identity',{...data,brand:identity.brand,rev:state.rev},'Contact layout'));
  } else if(page==='Contact layout') {
    if(!identity) {
      node(view,'p','Select a brand before reviewing a layout.');
      button(box(view,'space'),'Manage brands',()=>show('Brands'),true);
    } else {
      node(view,'p','Review the identity and visible fields together. No messages will be sent.');
      const grid=box(view,'grid');
      const card=box(grid);
      node(card,'h2','Business identity');
      list(card,{'Brand':identity.brand,'Email':identity.email,'Address':identity.address,'Account':identity.alias,'Settings':state.settings});
      const editor=box(grid);
      node(editor,'h2','Visible fields');
      node(editor,'p','Hidden fields keep their values. No records are rewritten.');
      const checks=[];
      for(const title of ['Name','Email','Phone','Company']) {
        const label=node(editor,'label');
        const input=node(label,'input');
        input.type='checkbox';input.value=title;input.checked=state.plan.fields.includes(title);
        input.disabled=title==='Name';checks.push(input);label.append(title);
        input.onchange=()=>{decision.hidden=true;save.disabled=false;};
      }
      const save=button(editor,'Prepare new review',()=>send('layout',{fields:checks.filter(c=>c.checked).map(c=>c.value),rev:state.rev}));
      const decision=box(view);
      const row=box(decision,'row');
      node(row,'h2',reviewed);
      node(row,'span','Revision '+state.rev,'tag');
      node(decision,'p',state.plan.fields.join(' · ')+' — Local review is valid for up to 24 hours.');
      node(decision,'code',state.digest);
      if(state.expired) node(decision,'p','Prepare a new review to continue.');
      else if(state.decision==null) {
        const actions=box(decision,'row space');
        for(const approve of [false,true]) button(actions,approve?'Approve layout':'Decline',()=>send('decide',{digest:state.digest,approve}),approve);
      }
    }
  } else if(page==='Starter recipes') {
    node(view,'p','Preview synthetic work. Your live contacts and business settings stay unchanged.');
    const grid=box(view,'grid');
    for(const [profession,label] of [['editor','Video editor'],['consultant','Consultant']]) {
      const panel=box(grid);
      node(panel,'h2',label);
      button(box(panel,'space'),'Preview '+profession,()=>send('sample',{profession}));
    }
    if(state.sample) {
      const panel=box(view);
      node(panel,'span','Sample only','tag');
      node(panel,'h2',state.sample);
      node(panel,'p','Live contacts · '+state.count);
      button(box(panel,'space'),'Close preview',()=>send('open'));
    }
  }
  const heading=view.querySelector('h1');
  heading.tabIndex=-1;heading.focus();
}
function fail(text){errorBox.textContent=text;errorBox.hidden=false;}
function submit(form,action){
  form.onsubmit=e=>{e.preventDefault();action(Object.fromEntries(new FormData(form)));};
}
function field(parent,title,name,options,value=''){
  const label=node(parent,'label',title);
  const input=node(label,options?'select':'input');
  input.name=name;input.required=true;
  if(options){
    input.add(new Option('Choose…',''));
    for(const opt of options) input.add(new Option(opt,opt));
  } else input.maxLength=160;
  input.value=value;
  return input;
}
for(const b of document.querySelectorAll('nav button')) b.onclick=()=>show(b.dataset.page);
spaces.onchange=()=>send('open',{workspace:spaces.value},'Overview');
byId('add').onclick=()=>show('New workspace');
send('list');
