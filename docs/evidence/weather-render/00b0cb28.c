/* WARNING: Removing unreachable block (ram,0x00b0cd30) */
/* Background_Customizable::Init(bool) */

void Background_Customizable::Init(bool param_1)

{
  undefined8 *puVar1;
  Background_Customizable *this;
  long lVar2;
  long lVar3;
  long lVar4;
  undefined4 local_60;
  undefined4 local_5c;

  this = (Background_Customizable *)(ulong)param_1;
                    /* try { // try from 00b0cb2c to 00c0cb53 has its CatchHandler @ 00b0d49c */
  lVar2 = *(long *)(this + 0x220);
  if (0 < (int)((ulong)(*(long *)(this + 0x228) - lVar2) >> 3) * -0x1ecc07b3) {
    lVar3 = 0;
    lVar4 = 0;
    do {
      puVar1 = (undefined8 *)(lVar2 + lVar3);
      SurfaceAnim::SetupAnim
                ((SurfaceAnim *)*puVar1,*(int *)(puVar1 + 0x59),*(int *)((long)puVar1 + 0x2cc));
      GetCamera();
      WorldCamera::GetCamWorldPos();
      lVar4 = lVar4 + 1;
      lVar3 = lVar3 + 0x428;
      *(undefined4 *)((long)puVar1 + 0x41c) = local_60;
      *(undefined4 *)(puVar1 + 0x84) = local_5c;
      lVar2 = *(long *)(this + 0x220);
    } while (lVar4 < (int)((ulong)(*(long *)(this + 0x228) - lVar2) >> 3) * -0x1ecc07b3);
  }
  SortObjectVector(this,(vector *)(this + 0x220));
  lVar2 = *(long *)(this + 0x238);
  if (0 < (int)((ulong)(*(long *)(this + 0x240) - lVar2) >> 3) * -0x1ecc07b3) {
    lVar3 = 0;
    lVar4 = 0;
    do {
      puVar1 = (undefined8 *)(lVar2 + lVar3);
      SurfaceAnim::SetupAnim
                ((SurfaceAnim *)*puVar1,*(int *)(puVar1 + 0x59),*(int *)((long)puVar1 + 0x2cc));
      GetCamera();
      WorldCamera::GetCamWorldPos();
      lVar4 = lVar4 + 1;
      lVar3 = lVar3 + 0x428;
      *(undefined4 *)((long)puVar1 + 0x41c) = local_60;
      *(undefined4 *)(puVar1 + 0x84) = local_5c;
      lVar2 = *(long *)(this + 0x238);
    } while (lVar4 < (int)((ulong)(*(long *)(this + 0x240) - lVar2) >> 3) * -0x1ecc07b3);
  }
  SortObjectVector(this,(vector *)(this + 0x238));
  lVar2 = *(long *)(this + 0x250);
                    /* try { // try from 00b0cc98 to 00c0cca3 has its CatchHandler @ 00b0d9c0 */
  if (0 < (int)((ulong)(*(long *)(this + 600) - lVar2) >> 3) * -0x1ecc07b3) {
    lVar3 = 0;
    lVar4 = 0;
    do {
      puVar1 = (undefined8 *)(lVar2 + lVar3);
                    /* try { // try from 00b0ccac to 00c0ccb3 has its CatchHandler @ 00b0d9cc */
                    /* try { // try from 00b0ccb8 to 00c0cccb has its CatchHandler @ 00b0d9d4 */
      SurfaceAnim::SetupAnim
                ((SurfaceAnim *)*puVar1,*(int *)(puVar1 + 0x59),*(int *)((long)puVar1 + 0x2cc));
      GetCamera();
      WorldCamera::GetCamWorldPos();
                    /* try { // try from 00b0cccc to 00c0ccdf has its CatchHandler @ 00b0d9dc */
      lVar4 = lVar4 + 1;
      lVar3 = lVar3 + 0x428;
      *(undefined4 *)((long)puVar1 + 0x41c) = local_60;
      *(undefined4 *)(puVar1 + 0x84) = local_5c;
                    /* try { // try from 00b0cce0 to 00c0ccf3 has its CatchHandler @ 00b0d9e4 */
      lVar2 = *(long *)(this + 0x250);
                    /* try { // try from 00b0ccf8 to 00c0cd27 has its CatchHandler @ 00b0d988 */
    } while (lVar4 < (int)((ulong)(*(long *)(this + 600) - lVar2) >> 3) * -0x1ecc07b3);
  }
  SortObjectVector(this,(vector *)(this + 0x250));
  return;
}
