'use strict';
const CACHE='social-hub-v3.4.0';
const BASE='/Launcher/';
const CORE=[
  BASE,
  BASE+'index.html',
  BASE+'pkg/social_hub.js',
  BASE+'pkg/social_hub_bg.wasm',
  BASE+'manifest.webmanifest',
  BASE+'icons/icon-192.png',
  BASE+'icons/icon-512.png',
  BASE+'icons/icon-512-maskable.png'
];
self.addEventListener('install',event=>{
  event.waitUntil((async()=>{
    const cache=await caches.open(CACHE);
    await cache.addAll(CORE);
    await self.skipWaiting();
  })());
});
self.addEventListener('activate',event=>{
  event.waitUntil((async()=>{
    const keys=await caches.keys();
    await Promise.all(keys.filter(k=>k!==CACHE).map(k=>caches.delete(k)));
    await self.clients.claim();
  })());
});
self.addEventListener('message',event=>{
  if(event.data?.type==='SKIP_WAITING') self.skipWaiting();
});
self.addEventListener('fetch',event=>{
  const req=event.request;
  const url=new URL(req.url);
  if(req.method!=='GET'||url.origin!==self.location.origin||!url.pathname.startsWith(BASE)) return;
  if(req.mode==='navigate'){
    event.respondWith((async()=>{
      try{
        const response=await fetch(req);
        if(response.ok){
          const cache=await caches.open(CACHE);
          await cache.put(BASE+'index.html',response.clone());
        }
        return response;
      }catch{
        return (await caches.match(BASE+'index.html')) || Response.error();
      }
    })());
    return;
  }
  event.respondWith((async()=>{
    const cached=await caches.match(req);
    if(cached) return cached;
    const response=await fetch(req);
    if(response.ok){
      const cache=await caches.open(CACHE);
      await cache.put(req,response.clone());
    }
    return response;
  })());
});
