/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Mascot::Update() */

void __thiscall Background_Mascot::Update(Background_Mascot *this)

{
  long lVar1;
  uint uVar2;
  long lVar3;
  long lVar4;
  int iVar5;
  ulong uVar6;
  float fVar7;
  float fVar8;
  undefined8 local_a0;
  undefined8 uStack_98;
  undefined8 local_90;
  undefined8 uStack_88;
  undefined8 local_80;
  undefined8 uStack_78;
  long local_68;

  lVar1 = ___stack_chk_guard;
  local_68 = ___stack_chk_guard;
  lVar3 = GetBaseApp();
  fVar8 = (float)*(int *)(lVar3 + 0x308) / 1000.0;
  GetCamera();
  WorldCamera::GetViewableWorldRect();
  if ((0.0 < *(float *)(this + 0x278)) &&
     (fVar7 = *(float *)(this + 0x278) - fVar8, *(float *)(this + 0x278) = fVar7, fVar7 <= 0.0)) {
    lVar3 = 0;
    *(undefined4 *)(this + 0x278) = 0;
    do {
      uStack_88 = uStack_78;
      local_90 = local_80;
                    /* WARNING: Load size is inaccurate */
      BkgdPineapple::Init(*(BkgdPineapple **)(this + 0x288),*(long *)(this + 0x2b0) + lVar3,
                          &local_90,0xffffffff);
      lVar3 = lVar3 + 0x20;
    } while (lVar3 != 0xc80);
    *(undefined4 *)(this + 0x28c) = *(undefined4 *)(this + 0x28);
    *(undefined4 *)(this + 0x290) = *(undefined4 *)(this + 0x2c);
  }
  lVar3 = 0;
  iVar5 = 0;
  do {
    fVar7 = (float)SinGamePulseByMS(2000);
    lVar4 = *(long *)(this + 0x2b0);
    *(float *)(lVar4 + lVar3 + 8) = fVar7 * 30.0;
    uStack_98 = uStack_78;
    local_a0 = local_80;
                    /* WARNING: Load size is inaccurate */
    uVar2 = BkgdUnFlip::Update(*(BkgdUnFlip **)(this + 0x288),lVar4 + lVar3,&local_a0,this[0x274]);
    lVar3 = lVar3 + 0x20;
    iVar5 = (uVar2 & 1) + iVar5;
  } while (lVar3 != 0xc80);
  if (0x19 < iVar5) {
    *(float *)(this + 0x278) = fVar8;
  }
  lVar3 = *(long *)(this + 0x228);
  lVar4 = *(long *)(this + 0x220);
  if (lVar3 != lVar4) {
    uVar6 = 0;
    do {
      iVar5 = (int)uVar6;
      if (*(long *)(lVar4 + (long)iVar5 * 0x428) == *(long *)(this + 0x2c8)) {
        lVar4 = lVar4 + (long)iVar5 * 0x428;
        fVar7 = *(float *)(lVar4 + 0xb8);
        fVar8 = (float)SinGamePulseByMS((int)*(float *)(lVar4 + 0xbc));
        *(float *)(lVar4 + 0xb0) = fVar7 * fVar8;
        *(undefined4 *)(lVar4 + 0xb4) = 0;
        *(undefined4 *)(lVar4 + 0x310) = 0x3f800000;
        lVar3 = *(long *)(this + 0x228);
        lVar4 = *(long *)(this + 0x220);
      }
      uVar6 = (ulong)(iVar5 + 1);
    } while (uVar6 < (ulong)((lVar3 - lVar4 >> 3) * 0x133f84cfe133f84d));
  }
  Background_Customizable::Update((Background_Customizable *)this);
  if (lVar1 == local_68) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}
