/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_NightSnow::Update() */

void __thiscall Background_NightSnow::Update(Background_NightSnow *this)

{
  long lVar1;
  uint uVar2;
  long lVar3;
  int iVar4;
  long lVar5;
  float fVar6;
  float fVar7;
  undefined8 local_90;
  undefined8 uStack_88;
  undefined8 local_80;
  undefined8 uStack_78;
  undefined8 local_70;
  undefined8 uStack_68;
  long local_58;

  lVar1 = ___stack_chk_guard;
  local_58 = ___stack_chk_guard;
  lVar3 = GetBaseApp();
  fVar7 = (float)*(int *)(lVar3 + 0x308) / 1000.0;
  fVar6 = *(float *)(this + 0x118) + fVar7 * 200.0 * 0.1;
  if (1024.0 <= fVar6) {
    fVar6 = fVar6 + -1024.0;
  }
  *(float *)(this + 0x118) = fVar6;
  GetCamera();
  WorldCamera::GetViewableWorldRect();
  if ((0.0 < *(float *)(this + 0x9c)) &&
     (fVar6 = *(float *)(this + 0x9c) - fVar7, *(float *)(this + 0x9c) = fVar6, fVar6 <= 0.0)) {
    lVar3 = 0;
    lVar5 = 0xfa;
    *(undefined4 *)(this + 0x9c) = 0;
    do {
      uStack_78 = uStack_68;
      local_80 = local_70;
      Snowflake::Init((Snowflake *)(*(long *)(this + 0x120) + lVar3),&local_80,0xffffffff);
      lVar3 = lVar3 + 0x14;
                    /* try { // try from 00b0c7b4 to 00c0c7cf has its CatchHandler @ 00b0ce5c */
      lVar5 = lVar5 + -1;
    } while (lVar5 != 0);
    *(undefined4 *)(this + 0xa4) = *(undefined4 *)(this + 0x28);
    *(undefined4 *)(this + 0xa8) = *(undefined4 *)(this + 0x2c);
  }
  lVar3 = 0;
  iVar4 = 0;
  lVar5 = 0xfa;
                    /* try { // try from 00b0c7d0 to 00c0c7db has its CatchHandler @ 00b0d0d4 */
  do {
    uStack_88 = uStack_68;
    local_90 = local_70;
    uVar2 = Snowflake::Update((Snowflake *)0x0,*(long *)(this + 0x120) + lVar3,&local_90);
    lVar3 = lVar3 + 0x14;
    iVar4 = (uVar2 & 1) + iVar4;
    lVar5 = lVar5 + -1;
  } while (lVar5 != 0);
  if (0x3e < iVar4) {
    *(float *)(this + 0x9c) = fVar7;
  }
  if (lVar1 == local_58) {
                    /* try { // try from 00b0c828 to 00c0c83b has its CatchHandler @ 00b0d104 */
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}
