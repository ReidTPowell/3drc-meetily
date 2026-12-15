import React from 'react';
import {afterAll,afterEach,expect,test} from 'bun:test';
import {GlobalRegistrator} from '@happy-dom/global-registrator';
import {act,create,type ReactTestRenderer} from 'react-test-renderer';
GlobalRegistrator.register({url:'http://tauri.localhost'});
const {ThemeProvider,APPEARANCE_KEY}=await import('../../src/contexts/ThemeContext');
const {AppearanceSettings}=await import('../../src/components/AppearanceSettings');
class Media extends EventTarget {matches=false;}
const media=new Media();
Object.defineProperty(window,'matchMedia',{configurable:true,value:()=>media});
let renderer:ReactTestRenderer;
afterEach(async()=>{await act(async()=>renderer?.unmount());localStorage.clear();document.documentElement.classList.remove('dark');media.matches=false;});
afterAll(async()=>{await GlobalRegistrator.unregister();});
const render=async()=>{await act(async()=>{renderer=create(<ThemeProvider><AppearanceSettings/></ThemeProvider>);});};
const select=async(mode:string)=>{await act(async()=>renderer.root.findAllByType('button').find(b=>b.props.children[1]===mode)!.props.onClick());};
test('saved appearance persists and manual mode ignores subsequent system changes',async()=>{
  localStorage.setItem(APPEARANCE_KEY,'dark');await render();expect(document.documentElement.classList.contains('dark')).toBe(true);
  await select('light');expect(localStorage.getItem(APPEARANCE_KEY)).toBe('light');expect(document.documentElement.classList.contains('dark')).toBe(false);
  await act(async()=>{media.matches=true;media.dispatchEvent(new Event('change'));});expect(document.documentElement.classList.contains('dark')).toBe(false);
});
test('system mode follows live appearance changes and invalid preferences fall back to system',async()=>{
  localStorage.setItem(APPEARANCE_KEY,'invalid');await render();expect(document.documentElement.classList.contains('dark')).toBe(false);
  await act(async()=>{media.matches=true;media.dispatchEvent(new Event('change'));});expect(document.documentElement.classList.contains('dark')).toBe(true);
  await select('light');await select('system');expect(document.documentElement.classList.contains('dark')).toBe(true);
});
