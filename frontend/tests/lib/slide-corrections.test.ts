import { expect,test } from 'bun:test';
import { correctedSegment,type SlideCorrection } from '../../src/lib/slide-corrections';
const correction=(original:string,replacement:string):SlideCorrection=>({segment_id:'one',original,replacement,visible_label:replacement,confidence:0.99,screenshot_id:'image',timestamp:12});
test('corrections preserve source identity and only replace exact unambiguous source phrases',()=>{
  const original='The YARP assay is inconclusive.';
  expect(correctedSegment(original,'one',[correction('YARP','YAP')])).toBe('The YAP assay is inconclusive.');
  expect(original).toContain('YARP');
  expect(correctedSegment(original,'another',[correction('YARP','YAP')])).toBe(original);
  expect(correctedSegment('YARP and YARP','one',[correction('YARP','YAP')])).toBe('YARP and YARP');
});
test('a replacement cannot trigger another correction or execute replacement syntax',()=>{
  expect(correctedSegment('YARP and YAP','one',[correction('YARP','YAP'),correction('YAP','TAZ')])).toBe('YAP and TAZ');
  expect(correctedSegment('YARP','one',[correction('YARP','$&')])).toBe('$&');
});
