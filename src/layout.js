// World coordinates shared by the SVG renderer and the layout search.
const W=238
const height=t=>t.cardHeight??(48+t.cols.length*33)
const pitch=W+136

function diagramLinks(tables,refs){
  const ports=new Map()
  tables.forEach((t,i)=>{
    ports.set(t.id,{i,offset:24})
    t.cols.forEach((c,j)=>ports.set(c.id,{i,offset:t.cardHeight?101+30*j:63.5+33*j}))
  })
  return refs.map(r=>({start:ports.get(r.from),end:ports.get(r.to)}))
}

function routes(positions,links){
  const lanes=new Map()
  return links.map(({start,end})=>{
    const a=positions[start.i],b=positions[end.i]
    const across=Math.abs(a.x-b.x)>W+52
    const dir=across||(a.junction&&a.x!==b.x)?Math.sign(b.x-a.x):(a.x<=0?-1:1)
    const side=across?-dir:dir
    const ax=a.x+(dir>0?W:0),bx=b.x+(side>0?W:0)
    const ay=a.y+start.offset,by=b.y+end.offset
    let mid=across?(ax+bx)/2:(dir>0?Math.max(ax,bx):Math.min(ax,bx))+dir*42
    // Stagger overlapping vertical runs so each relationship can be selected.
    const lo=Math.min(ay,by),hi=Math.max(ay,by)
    for(const offset of [0,12,-12,24,-24]){
      const lane=mid+offset
      if(Math.min(Math.abs(lane-ax),Math.abs(lane-bx))<28)continue
      const used=lanes.get(lane)||[]
      if(used.some(([l,h])=>lo<h&&hi>l))continue
      used.push([lo,hi])
      lanes.set(lane,used)
      mid=lane
      break
    }
    return {ax,ay,bx,by,mid,dir,end:side}
  })
}

function layoutTables(tables,refs,aspect){
  const n=tables.length
  if(!n)return []
  const links=diagramLinks(tables,refs)
  const neighbors=tables.map(()=>new Set())
  for(const {start:a,end:b} of links){
    if(a.i===b.i)continue
    neighbors[a.i].add(b.i)
    neighbors[b.i].add(a.i)
  }
  const indices=tables.map((_,i)=>i)
  const heights=tables.map(height)
  const mean=heights.reduce((sum,h)=>sum+h,0)/n
  const ideal=Math.max(1,Math.round(Math.sqrt(n*(mean+85)*aspect/pitch)))
  const byDegree=indices.slice().sort((a,b)=>neighbors[b].size-neighbors[a].size)
  let best,lowest=Infinity

  function consider(columns){
    const positions=[]
    let bottom=0
    columns.forEach((ids,col)=>{
      let y=0
      for(const i of ids){
        positions[i]={x:col*pitch,y}
        bottom=Math.max(bottom,y+heights[i])
        y+=Math.ceil((heights[i]+85)/17)*17
      }
    })
    const width=(columns.length-1)*pitch+W
    let cost=Math.max(width/aspect,bottom)*2
    const paths=routes(positions,links)
    for(const {ax,ay,bx,by,mid} of paths){
      cost+=Math.abs(ax-mid)+Math.abs(bx-mid)+Math.abs(ay-by)
      // Prefer adjacent columns, keeping lines out of unrelated tables.
      if(Math.abs(ax-bx)>pitch)cost+=10000
    }
    if(cost>=lowest)return
    // Count intersections of horizontal and vertical segments. Ignore shared endpoints.
    for(let i=0;i<paths.length;i++){
      const a=paths[i]
      for(let j=Math.max(0,i-200);j<i;j++){
        const b=paths[j]
        cost+=3000*(crossings(a,b)+crossings(b,a))
        if(cost>=lowest)return
      }
    }
    if(cost<lowest){lowest=cost;best=positions}
  }

  function crossings(a,b){
    const inside=(x,l,r)=>x>Math.min(l,r)&&x<Math.max(l,r)
    return Number(inside(b.mid,a.ax,a.mid)&&inside(a.ay,b.ay,b.by))+
      Number(inside(b.mid,a.bx,a.mid)&&inside(a.by,b.ay,b.by))
  }

  // Try different roots. Breadth-first layers keep linked tables at most one
  // column apart. Fold long chains back across the canvas to limit their width.
  const roots=links.length?byDegree.slice(0,n>100?3:12):[0]
  const widths=new Set([ideal,ideal+1,Math.max(1,ideal-1)])
  for(const root of roots){
    const order=[],depth=[],seen=new Set()
    for(const first of [root,...byDegree]){
      if(seen.has(first))continue
      const queue=[first]
      seen.add(first)
      depth[first]=0
      for(let i=0;i<queue.length;i++){
        const u=queue[i]
        order.push(u)
        for(const v of neighbors[u]){
          if(seen.has(v))continue
          seen.add(v)
          depth[v]=depth[u]+1
          queue.push(v)
        }
      }
    }
    for(const count of widths){
      const layers=[],grid=[]
      order.forEach((id,i)=>{
        const d=depth[id]%(2*count)
        const col=d<count?d:2*count-1-d
        ;(layers[col]??=[]).push(id)
        const row=Math.floor(i/count)
        const x=row%2?count-1-i%count:i%count
        ;(grid[x]??=[]).push(id)
      })
      consider(grid)
      if(!links.length)continue
      consider(layers)
      // Reorder each column by the average order of its neighbors.
      const rank=[]
      layers.forEach(ids=>ids.forEach((id,i)=>rank[id]=i))
      for(let pass=0;pass<3;pass++){
        const average=neighbors.map((set,i)=>set.size?
          [...set].reduce((sum,v)=>sum+rank[v],0)/set.size:rank[i])
        for(const ids of layers){
          ids.sort((a,b)=>average[a]-average[b])
          ids.forEach((id,i)=>rank[id]=i)
        }
        consider(layers)
      }
    }
  }
  return best
}

// Store bends relative to the automatic route so moving both tables moves the line too.
function edgeGeometry(route,offset={}){
  const {ax,ay,bx,by,mid,dir,end}=route
  const left=ax+dir*(25+(offset.left||0))
  const right=bx+end*(25+(offset.right||0))
  const y1=ay+(offset.first||0),y2=by+(offset.last||0)
  const center=mid+(offset.center||0)
  const points=[[ax,ay],[left,ay],[left,y1],[center,y1],[center,y2],[right,y2],[right,by],[bx,by]]
  const names=['first','left','first','center','last','right','last']
  const segments=[]
  const corners=[]
  for(const [i,p] of points.entries()){
    if(i){
      const q=points[i-1]
      if(p[0]===q[0]&&p[1]===q[1])continue
      const key=y1===y2&&(i===3||i===5||i===1&&ay===y1||i===7&&by===y2)?'both':names[i-1]
      segments.push({key,a:q,b:p})
    }
    const a=corners.at(-2),b=corners.at(-1)
    if(a&&[0,1].some(k=>a[k]===b[k]&&b[k]===p[k]))corners.pop()
    corners.push(p)
  }
  let path='M'+corners[0]
  for(let i=1;i<corners.length-1;i++){
    const a=corners[i-1],b=corners[i],c=corners[i+1]
    const radius=Math.min(10,Math.hypot(a[0]-b[0],a[1]-b[1])/2,Math.hypot(c[0]-b[0],c[1]-b[1])/2)
    const toward=p=>b.map((v,k)=>v+Math.sign(p[k]-v)*radius)
    path+=' L'+toward(a)+' Q'+b+' '+toward(c)
  }
  return {path:path+' L'+corners.at(-1),segments}
}
