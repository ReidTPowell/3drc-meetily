from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
import hashlib,json,re,shutil,urllib.request,zipfile
BASE=Path(__file__).resolve().parents[2]/'build-tools/vulkan-auto'
BASE.mkdir(parents=True,exist_ok=True)
sources=[('google/shaderc','v2024.3',BASE/'shaderc'),('KhronosGroup/glslang','467ce01c71e38cf01814c48987a5c0dadd914df4',BASE/'shaderc/third_party/glslang'),('KhronosGroup/SPIRV-Headers','2a9b6f951c7d6b04b6c21fe1bf3f475b68b84801',BASE/'shaderc/third_party/spirv-headers'),('KhronosGroup/SPIRV-Tools','01c8438ee4ac52c248119b7e03e0b021f853b51a',BASE/'shaderc/third_party/spirv-tools'),('KhronosGroup/Vulkan-Headers','v1.3.296',BASE/'headers')]
PINS={'google/shaderc': '5529181863ee0d4a88913341aaba9ed729edfa7f480abf72406cfe728ca2c11d', 'KhronosGroup/glslang': '485a7bd663008a1c224492ec4302bdb38e0961e4cd5ef880075359f869c8a99a', 'KhronosGroup/SPIRV-Headers': '104a04b4a179253e82531b75d9273d556e552c911be613d703638d67a804bce3', 'KhronosGroup/SPIRV-Tools': '7a218afc7723c7a82419b253a2cced2e918142e6cfd0165e03bf59f8a6d57851', 'KhronosGroup/Vulkan-Headers': '45a8c99f867a686b85bbb6fa460dad41840ecfa1ca111a29f044387f47308dce'}
def download(item):
 repo,ref,dest=item;archive=BASE/(repo.replace('/','-')+'-'+ref+'.zip')
 if not archive.exists():
  with urllib.request.urlopen(f'https://codeload.github.com/{repo}/zip/{ref}',timeout=90) as response,archive.open('wb') as out:shutil.copyfileobj(response,out)
 checksum=hashlib.file_digest(archive.open('rb'),'sha256').hexdigest()
 assert checksum==PINS[repo], 'Pinned Vulkan build source checksum mismatch'
 with zipfile.ZipFile(archive) as z:
  for entry in z.infolist():
   parts=Path(entry.filename).parts[1:]
   if not parts or entry.is_dir():continue
   path=dest.joinpath(*parts).resolve();assert path.is_relative_to(dest.resolve())
   path.parent.mkdir(parents=True,exist_ok=True)
   with z.open(entry) as src,path.open('wb') as out:shutil.copyfileobj(src,out)
 return {'repository':repo,'ref':ref,'archive_sha256':checksum}
print('Preparing pinned public shader compiler sources.',flush=True)
# Prepare the parent source first; dependency extraction is independent after it.
provenance=[download(sources[0])]
with ThreadPoolExecutor(max_workers=4) as pool:provenance+=list(pool.map(download,sources[1:]))
sdk=BASE/'SDK';(sdk/'Lib').mkdir(parents=True,exist_ok=True);(sdk/'Bin').mkdir(exist_ok=True)
shutil.copytree(BASE/'headers/include',sdk/'Include',dirs_exist_ok=True)
(BASE/'source-provenance.json').write_text(json.dumps(provenance,indent=2))
print('Pinned source dependencies and Vulkan headers prepared.',flush=True)
