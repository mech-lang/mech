const fs=require('node:fs'),vm=require('node:vm'),assert=require('node:assert/strict')
const src=fs.readFileSync(process.argv[2],'utf8')
assert(!src.includes('\\"')&&!src.includes('\\n'))
const el=(tag)=>({tag,children:[],append(...a){this.children.push(...a)},replaceChildren(...a){this.children=a},addEventListener(k,h){this[k]=h},createTHead(){let e=el('thead');this.append(e);return e},createTBody(){let e=el('tbody');this.append(e);return e},insertRow(){let e=el('tr');this.append(e);return e},setAttribute(k,v){this[k]=v}})
const map={}
for (const m of src.matchAll(/id="([^"]+)"/g)) { assert(!map[m[1]]);map[m[1]]=el(m[1]) }
const root=map['ms-fold-comparison']
root.querySelector=s=>map[s.slice(1)]
const select=map['ms-order']
select.options=Array.from(src.matchAll(/<option value="([^"]+)"/g),m=>({value:m[1]}))
select.value=select.options[0].value
map['ms-bounds'].checked=true
map['ms-values'].textContent=src.match(/id="ms-values">([^<]+)<\/script>/)[1]
const data=JSON.parse(map['ms-values'].textContent)
const document={createElement:el,getElementById:s=>map[s]}
const window={addEventListener:(k,f)=>{window[k]=f},openai:{setWidgetState:async s=>{window.saved=s}}}
vm.runInNewContext(src.match(/<script>([\s\S]*?)<\/script>/)[1],{window,document})
const results=()=>map['ms-results'].children.map(section=>section.children[1].children[0].children[1].children)
const identity=()=>results().flatMap(group=>group.slice(1).map(r=>r.children[0].textContent+'/'+r.children[0].children[0].textContent))
assert.deepEqual(results().map(x=>x.length),[31,10])
assert.equal(new Set(identity()).size,39)
const first=identity()[0]
for (const opt of select.options) {
    select.value=opt.value
    select.change()
    assert.deepEqual(results().map(x=>x.length),[31,10])
    const rendered=results()
    for(const [g,group] of rendered.entries()) {
        for(const r of group.slice(1)) {
            const [name,whole,gain,entry,gain2]=r.children
            let record=data.groups[g].rows.find(row=>row.name===name.textContent && row.size===name.children[0].textContent)
            assert(record)
            for (const [e,lane] of [[whole,'whole'],[entry,'entry']]) {
                assert.equal(e.children[1].textContent,record[lane][1].toFixed(3)+'×'+(record[lane][4]<1?' ✓':''))
                assert.equal(e.children.length,3)
            }
        }
    }
}
assert.notEqual(first,identity()[0])
map['ms-bounds'].checked=false
map['ms-bounds'].change()
assert.equal(results()[0][1].children[1].children.length,2)
assert.equal(window.saved.privateContent.bounds,false)
console.log('Verified all 39 identities, both ratios, strict parity, all seven sort modes, confidence display and saved state',map['ms-shas'].textContent)
