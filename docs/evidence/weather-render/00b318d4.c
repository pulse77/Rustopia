/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Pineapple::Update() */

void __thiscall Background_Pineapple::Update(Background_Pineapple *this)

{
  long lVar1;
  uint uVar2;
  long lVar3;
  int iVar4;
  float fVar5;
  float fVar6;
  undefined8 local_80;
  undefined8 uStack_78;
  undefined8 local_70;
  undefined8 uStack_68;
  undefined8 local_60;
  undefined8 uStack_58;
  long local_48;

  lVar1 = ___stack_chk_guard;
                    /* catch() { ... } // from try @ 00b3076c with catch @ 00b318f4 */
  local_48 = ___stack_chk_guard;
  lVar3 = GetBaseApp();
  fVar6 = (float)*(int *)(lVar3 + 0x308) / 1000.0;
  GetCamera();
  WorldCamera::GetViewableWorldRect();
                    /* catch() { ... } // from try @ 00b30888 with catch @ 00b3192c */
  if ((0.0 < *(float *)(this + 0xa4)) &&
     (fVar5 = *(float *)(this + 0xa4) - fVar6, *(float *)(this + 0xa4) = fVar5, fVar5 <= 0.0)) {
    lVar3 = 0;
    *(undefined4 *)(this + 0xa4) = 0;
    do {
      uStack_68 = uStack_58;
      local_70 = local_60;
                    /* WARNING: Load size is inaccurate */
                    /* catch() { ... } // from try @ 00b308dc with catch @ 00b31964 */
      BkgdPineapple::Init(*(BkgdPineapple **)(this + 0xb8),*(long *)(this + 200) + lVar3,&local_70,
                          0xffffffff);
      lVar3 = lVar3 + 0x20;
    } while (lVar3 != 0xc80);
    *(undefined4 *)(this + 0xbc) = *(undefined4 *)(this + 0x28);
    *(undefined4 *)(this + 0xc0) = *(undefined4 *)(this + 0x2c);
  }
  lVar3 = 0;
  iVar4 = 0;
  do {
    uStack_78 = uStack_58;
    local_80 = local_60;
                    /* WARNING: Load size is inaccurate */
                    /* catch() { ... } // from try @ 00b30a04 with catch @ 00b3199c */
    uVar2 = BkgdPineapple::Update
                      (*(BkgdPineapple **)(this + 0xb8),*(long *)(this + 200) + lVar3,&local_80,
                       this[0xa0]);
    lVar3 = lVar3 + 0x20;
    iVar4 = (uVar2 & 1) + iVar4;
  } while (lVar3 != 0xc80);
  if (0x19 < iVar4) {
    *(float *)(this + 0xa4) = fVar6;
  }
  if (lVar1 == local_48) {
                    /* catch() { ... } // from try @ 00b30e24 with catch @ 00b319dc */
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}
