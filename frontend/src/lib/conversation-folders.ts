export interface ConversationItem {id:string;title:string;type:'folder'|'file';children?:ConversationItem[]}
export interface GroupMembership {meeting_id:string;group_id:string;label:string}
export function conversationItems(meetings:{id:string;title:string}[],memberships:GroupMembership[]):ConversationItem[] {
  const byMeeting=new Map(memberships.map(g=>[g.meeting_id,g]));
  const folders=new Map<string,ConversationItem>();
  const items:ConversationItem[]=[];
  for(const meeting of meetings) {
    const item:ConversationItem={...meeting,type:'file'};
    const membership=byMeeting.get(meeting.id);
    if(!membership){items.push(item);continue;}
    let folder=folders.get(membership.group_id);
    if(!folder){folder={id:membership.group_id,title:membership.label,type:'folder',children:[]};folders.set(folder.id,folder);items.push(folder);}
    folder.children!.push(item);
  }
  return [{id:'meetings',title:'Meeting Notes',type:'folder',children:items}];
}
export function filterConversations(items:ConversationItem[],query:string,matched:Set<string>):ConversationItem[] {
  const lower=query.trim().toLowerCase();
  return items.flatMap(item=>{
    if(item.type==='folder'){
      const children=filterConversations(item.children??[],query,matched);
      return children.length?[{...item,children}]:[];
    }
    return matched.has(item.id)||item.title.toLowerCase().includes(lower)?[item]:[];
  });
}
