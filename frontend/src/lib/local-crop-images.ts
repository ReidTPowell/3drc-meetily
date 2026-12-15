import { screenshotService } from '@/services/screenshotService';
import type { CaptureRegion } from '@/services/screenshotService';

const PREFIX = 'meetily-crop://';
const REFERENCE = /^meetily-crop:\/\/local\/([^/]+)\/([a-f0-9]{8}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{4}-[a-f0-9]{12})(?:\?([^#]+))?$/i;

export function parseLocalCropReference(value: string): { meetingId: string; screenshotId: string; region?: CaptureRegion } | null {
  if (!value.startsWith(PREFIX)) return null;
  const match = REFERENCE.exec(value);
  if (!match) throw new Error('Invalid local crop reference.');
  const reference: { meetingId: string; screenshotId: string; region?: CaptureRegion } = { meetingId: decodeURIComponent(match[1]), screenshotId: match[2] };
  if (match[3]) {
    const query = new URLSearchParams(match[3]);
    if ([...query.keys()].length !== 4 || ['x','y','w','h'].some(key => !query.has(key) || !query.get(key)?.trim())) throw new Error('Invalid figure crop.');
    const [x,y,width,height] = ['x','y','w','h'].map(key => Number(query.get(key)));
    if (![x,y,width,height].every(Number.isFinite) || x<0 || y<0 || width<0.05 || height<0.05 || x+width>1.000001 || y+height>1.000001) throw new Error('Invalid figure crop.');
    reference.region = {x,y,width,height};
  }
  return reference;
}

async function localImage(reference: NonNullable<ReturnType<typeof parseLocalCropReference>>) {
  return reference.region ? screenshotService.cropImage(reference.meetingId, reference.screenshotId, reference.region) : screenshotService.image(reference.meetingId, reference.screenshotId);
}

/** Resolve at display/copy time; saved documents retain small, stable local IDs. */
export async function resolveLocalCropImage(value: string): Promise<string> {
  const reference = parseLocalCropReference(value);
  if (!reference) return value;
  try { return await localImage(reference); }
  catch {
    return 'data:image/svg+xml;charset=utf-8,' + encodeURIComponent('<svg xmlns="http://www.w3.org/2000/svg" width="640" height="100"><rect width="640" height="100" fill="#f1f5f9"/><text x="24" y="58" font-family="Arial" font-size="20" fill="#475569">Referenced screen crop is unavailable</text></svg>');
  }
}

export async function inlineReportImages(html: string): Promise<string> {
  const document = new DOMParser().parseFromString(html, 'text/html');
  document.querySelectorAll('script, iframe, object, embed, link').forEach(element => element.remove());
  document.querySelectorAll('*').forEach(element => {
    [...element.attributes].forEach(attribute => {
      if (/^on/i.test(attribute.name)) element.removeAttribute(attribute.name);
    });
    if (element.hasAttribute('href') && !/^(https?:|mailto:|#)/i.test(element.getAttribute('href') ?? '')) element.removeAttribute('href');
  });
  await Promise.all([...document.querySelectorAll('img')].map(async image => {
    const source = image.getAttribute('src') ?? '';
    image.removeAttribute('data-url');
    try {
      if (source.startsWith(PREFIX)) {
        const reference = parseLocalCropReference(source);
        if (!reference) throw new Error('Invalid crop reference.');
        image.setAttribute('src', await localImage(reference));
      }
      else if (!/^data:image\/(png|jpeg|webp);base64,/i.test(source)) throw new Error('External image omitted.');
    } catch {
      const missing = document.createElement('p');
      missing.textContent = `[Image unavailable: ${image.getAttribute('alt') || 'screen crop'}]`;
      image.replaceWith(missing);
    }
  }));
  return document.body.innerHTML;
}

export function illustratedReportDocument(body: string): string {
  return `<!doctype html><html lang="en"><head><meta charset="utf-8"><title>Scientific review report</title><style>
body{font-family:Arial,sans-serif;color:#172033;line-height:1.5;max-width:1000px;margin:40px auto;padding:0 24px}
h1{font-size:26px;border-bottom:3px solid #1e3a5f;padding-bottom:12px}h2{font-size:19px;color:#1e3a5f;border-bottom:1px solid #cbd5e1;margin-top:30px;break-after:avoid}
table{border-collapse:collapse;width:100%;font-size:12px;margin:12px 0}th,td{border:1px solid #cbd5e1;padding:8px;vertical-align:top}th{background:#eef3f8;text-align:left}
img{display:block;max-width:100%;height:auto;margin:18px auto;border:1px solid #cbd5e1}figure{break-inside:avoid}p,li{font-size:14px}a{color:#1e40af}
@media print{body{max-width:none;margin:0;padding:0}h2{break-after:avoid}img,table{break-inside:avoid}@page{margin:18mm}}
</style></head><body>${body}</body></html>`;
}
