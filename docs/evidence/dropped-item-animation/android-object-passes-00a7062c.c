/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* WorldRenderer::DrawObjects() */

void __thiscall WorldRenderer::DrawObjects(WorldRenderer *this)

{
  uint uVar1;
  ushort uVar2;
  ulong uVar3;
  int iVar4;
  BaseApp *this_00;
  long lVar5;
  WorldObject *this_01;
  ulong uVar6;
  ulong uVar7;
  float fVar8;
  undefined8 local_a8;
  undefined1 auStack_a0 [16];
  void *local_90;
  void *local_88;
  undefined8 uStack_80;
  long local_78;

                    /* try { // try from 00a7063c to 00b70657 has its CatchHandler @ 00a7460c */
  local_78 = ___stack_chk_guard;
  local_88 = (void *)0x0;
  uStack_80 = 0;
  local_90 = (void *)0x0;
  lVar5 = *(long *)(this + 8);
  GetCamera();
  WorldCamera::GetViewableWorldRect();
                    /* try { // try from 00a70684 to 00b7068f has its CatchHandler @ 00a74aa8 */
  WorldObjectMap::AddObjectsTouchingWorldRect((WorldObjectMap *)(lVar5 + 0x48),auStack_a0,&local_90)
  ;
  local_a8 = 0;
  if (local_88 != local_90) {
                    /* try { // try from 00a706bc to 00b706eb has its CatchHandler @ 00a749d4 */
    uVar3 = 1;
    uVar7 = 0;
    do {
      uVar6 = uVar3;
      uVar2 = *(ushort *)(*(long *)((long)local_90 + uVar7 * 8) + 0x10);
      this_00 = (BaseApp *)GetBaseApp();
      BaseApp::GetActiveTimingSystem(this_00);
      iVar4 = GetTick();
                    /* try { // try from 00a706fc to 00b7070f has its CatchHandler @ 00a746a0 */
      fVar8 = (float)SinPulseByCustomTimerMS
                               (((uint)uVar2 * 10) % 600 + 1000,
                                iVar4 + (uint)*(ushort *)
                                               (*(long *)((long)local_90 + uVar7 * 8) + 0x10) * 10);
      fVar8 = (float)SinToZeroToOneRange(fVar8);
                    /* try { // try from 00a70710 to 00b70743 has its CatchHandler @ 00a7269c */
      local_a8 = CONCAT44(fVar8 * 3.0 + 8.0,0x41000000);
      this_01 = *(WorldObject **)((long)local_90 + uVar7 * 8);
      uVar1 = *(uint *)(this_01 + 0x10);
      fVar8 = (float)WorldObject::GetScaleEffect(this_01);
                    /* try { // try from 00a70744 to 00b7075f has its CatchHandler @ 00a746a8 */
      DrawObject(this,uVar1 & 0xffff,(CL_Vec2 *)(this_01 + 8),(CL_Vec2 *)&local_a8,
                 (uchar)(uVar1 >> 0x18),fVar8,false,0,*(WorldObject **)((long)local_90 + uVar7 * 8),
                 false,false,true);
      uVar3 = (ulong)((int)uVar6 + 1);
      uVar7 = uVar6;
    } while (uVar6 < (ulong)((long)local_88 - (long)local_90 >> 3));
  }
  if (local_90 != (void *)0x0) {
    operator_delete(local_90);
  }
                    /* try { // try from 00a7078c to 00b70797 has its CatchHandler @ 00a74aac */
  if (___stack_chk_guard == local_78) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}
