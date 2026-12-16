/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Growch::Update() */

void __thiscall Background_Growch::Update(Background_Growch *this)

{
  long lVar1;
  int iVar2;
  uint uVar3;
  BaseApp *this_00;
  long lVar4;
  long lVar5;
  float fVar6;
  float fVar7;
  float fVar8;
  float fVar9;
  undefined8 local_90;
  undefined8 uStack_88;
  undefined8 local_80;
  undefined8 uStack_78;
  undefined8 local_70;
  undefined8 uStack_68;
  long local_58;

  lVar1 = ___stack_chk_guard;
  local_58 = ___stack_chk_guard;
  this_00 = (BaseApp *)GetBaseApp();
  iVar2 = BaseApp::GetDeltaTick(this_00);
  fVar9 = (float)iVar2 / (C_ONE_THOUSAND + DAT_015f908c * -0.5);
  Growch::Update(*(Growch **)(this + 0x120));
  fVar6 = fVar9 * 250.0;
  fVar8 = *(float *)(this + 0x128) + fVar6 * 0.1;
  fVar7 = *(float *)(this + 300) + fVar6 * 0.2;
  fVar6 = fVar6 * 0.3 + *(float *)(this + 0x130);
  *(float *)(this + 0x128) = fVar8;
  *(float *)(this + 300) = fVar7;
  *(float *)(this + 0x130) = fVar6;
  if (512.0 <= fVar8) {
    *(float *)(this + 0x128) = fVar8 + -512.0;
  }
  if (512.0 <= fVar7) {
    *(float *)(this + 300) = fVar7 + -512.0;
  }
  if (512.0 <= fVar6) {
    *(float *)(this + 0x130) = fVar6 + -512.0;
  }
  GetCamera();
  WorldCamera::GetViewableWorldRect();
                    /* catch() { ... } // from try @ 00b08994 with catch @ 00b08cc8 */
                    /* catch() { ... } // from try @ 00b089a8 with catch @ 00b08ccc */
  if ((0.0 < *(float *)(this + 0x9c)) &&
     (fVar6 = *(float *)(this + 0x9c) - fVar9, *(float *)(this + 0x9c) = fVar6, fVar6 <= 0.0)) {
    lVar4 = 0;
    lVar5 = 0xfa;
    *(undefined4 *)(this + 0x9c) = 0;
    do {
      uStack_78 = uStack_68;
      local_80 = local_70;
      Snowflake::Init((Snowflake *)(*(long *)(this + 0x138) + lVar4),&local_80,0xffffffff);
      lVar4 = lVar4 + 0x14;
      lVar5 = lVar5 + -1;
    } while (lVar5 != 0);
    *(undefined4 *)(this + 0xa4) = *(undefined4 *)(this + 0x28);
    *(undefined4 *)(this + 0xa8) = *(undefined4 *)(this + 0x2c);
  }
                    /* catch() { ... } // from try @ 00b089dc with catch @ 00b08d10 */
                    /* catch() { ... } // from try @ 00b089f0 with catch @ 00b08d18 */
  lVar4 = 0;
  iVar2 = 0;
  lVar5 = 0xfa;
  do {
    uStack_88 = uStack_68;
    local_90 = local_70;
    uVar3 = Snowflake::Update((Snowflake *)0xc2c80000,*(long *)(this + 0x138) + lVar4,&local_90);
    lVar4 = lVar4 + 0x14;
    iVar2 = (uVar3 & 1) + iVar2;
    lVar5 = lVar5 + -1;
                    /* catch() { ... } // from try @ 00b08a80 with catch @ 00b08d50 */
  } while (lVar5 != 0);
                    /* catch() { ... } // from try @ 00b08a90 with catch @ 00b08d58 */
  if (0x3e < iVar2) {
    *(float *)(this + 0x9c) = fVar9;
  }
  if (lVar1 == local_58) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}
