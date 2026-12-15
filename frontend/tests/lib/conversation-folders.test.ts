import {expect,test} from 'bun:test';
import {conversationItems,filterConversations} from '../../src/lib/conversation-folders';
test('topic folders retain every meeting once and nested transcript search finds its source',()=>{
  const items=conversationItems([{id:'a',title:'Structural review'},{id:'b',title:'Receptor follow-up'},{id:'c',title:'Seed experiments'}],[{meeting_id:'a',group_id:'topic-1',label:'Receptor study'},{meeting_id:'b',group_id:'topic-1',label:'Receptor study'}]);
  expect(items[0].children?.length).toBe(2);
  expect(items[0].children?.[0].children?.map(i=>i.id)).toEqual(['a','b']);
  const result=filterConversations(items,'binding',new Set(['b']));
  expect(result[0].children?.[0].children?.map(i=>i.id)).toEqual(['b']);
  expect(filterConversations(items,'seed',new Set())[0].children?.[0].id).toBe('c');
  expect(filterConversations(items,'missing',new Set())).toEqual([]);
});
