
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* BkgdPineapple::Update(CL_Rectf, bool, float) */

undefined8 __thiscall
BkgdPineapple::Update(BkgdPineapple *param_1,BkgdPineapple *this,float *param_3,ulong param_4)

{
  long lVar1;
  long lVar2;
  float *pfVar3;
  undefined8 uVar4;
  float fVar5;
  float fVar6;
  float fVar7;
  float fVar8;
  float fVar9;
  float fVar10;
  float local_88;
  float fStack_84;
  float local_80;
  float fStack_7c;
  float local_78;
  float local_74;
  float local_70;
  float fStack_6c;
  float local_68;
  float local_64;
  float local_60;
  float local_5c;
  float local_58;
  float local_54;
  float local_50;
  float local_4c;
  long local_48;
  
  lVar1 = ___stack_chk_guard;
                    /* catch() { ... } // from try @ 00b30ec8 with catch @ 00b31a14 */
  local_48 = ___stack_chk_guard;
  lVar2 = GetBaseApp();
                    /* catch() { ... } // from try @ 00b30588 with catch @ 00b31a4c */
  fVar5 = (float)*(int *)(lVar2 + 0x308) / 1000.0;
                    /* catch() { ... } // from try @ 00b30618 with catch @ 00b31a60 */
                    /* catch() { ... } // from try @ 00b3062c with catch @ 00b31a68 */
  fVar9 = *(float *)this + fVar5 * *(float *)(this + 8) * (*(float *)(this + 0x18) + 0.5);
  fVar7 = *(float *)(this + 4) + fVar5 * *(float *)(this + 0xc) * (*(float *)(this + 0x18) + 0.5);
  *(float *)this = fVar9;
  *(float *)(this + 4) = fVar7;
  this[0x1c] = (BkgdPineapple)(*(float *)(this + 8) <= 0.0);
  if ((param_4 & 1) == 0) {
    *(undefined4 *)(this + 0x10) = 0;
  }
  else {
    *(float *)(this + 0x10) = *(float *)(this + 0x10) + fVar5 * *(float *)(this + 0x14);
  }
  fVar6 = param_3[2];
  fVar8 = *param_3;
                    /* catch() { ... } // from try @ 00b30650 with catch @ 00b31aa0 */
                    /* catch() { ... } // from try @ 00b30690 with catch @ 00b31aa8 */
  fVar10 = (fVar6 - fVar8) * 0.0625;
                    /* catch() { ... } // from try @ 00b306a4 with catch @ 00b31ab0 */
  if (fVar8 - fVar10 <= fVar9) {
    if (fVar9 <= fVar10 + fVar6) {
      fVar9 = param_3[3];
      if (fVar7 <= fVar10 + fVar9) {
                    /* catch() { ... } // from try @ 00b307c8 with catch @ 00b31b70 */
                    /* catch() { ... } // from try @ 00b3083c with catch @ 00b31b78 */
        if (param_3[1] - fVar10 <= fVar7) {
                    /* catch() { ... } // from try @ 00b30938 with catch @ 00b31ba4 */
          fVar5 = fVar5 * SUB84(param_1,0) + *(float *)(this + 0xc);
                    /* catch() { ... } // from try @ 00b309d4 with catch @ 00b31bb8 */
          if (200.0 < fVar5) {
            fVar5 = 200.0;
          }
          uVar4 = 0;
                    /* catch() { ... } // from try @ 00b30a74 with catch @ 00b31bc0 */
          if (fVar5 <= -200.0) {
            fVar5 = -200.0;
          }
          *(float *)(this + 0xc) = fVar5;
                    /* catch() { ... } // from try @ 00b30a98 with catch @ 00b31bc8 */
        }
        else {
                    /* catch() { ... } // from try @ 00b3085c with catch @ 00b31b80 */
                    /* catch() { ... } // from try @ 00b30870 with catch @ 00b31b94 */
          uVar4 = 1;
          local_88 = fVar8;
          fStack_84 = param_3[1];
          local_80 = fVar6;
          fStack_7c = fVar9;
          Init(param_1,this,&local_88,1);
                    /* catch() { ... } // from try @ 00b308c8 with catch @ 00b31b9c */
        }
        goto LAB_00b31b44;
      }
      local_74 = param_3[1];
      uVar4 = 0;
                    /* catch() { ... } // from try @ 00b3072c with catch @ 00b31b28 */
      pfVar3 = &local_78;
                    /* catch() { ... } // from try @ 00b30740 with catch @ 00b31b30 */
      local_78 = fVar8;
      local_70 = fVar6;
      fStack_6c = fVar9;
    }
    else {
      local_64 = param_3[1];
      pfVar3 = &local_68;
      uVar4 = 2;
      local_5c = param_3[3];
      local_68 = fVar8;
      local_60 = fVar6;
    }
  }
  else {
                    /* catch() { ... } // from try @ 00b306b8 with catch @ 00b31ab8 */
    local_54 = param_3[1];
                    /* catch() { ... } // from try @ 00b306d0 with catch @ 00b31ac0 */
    pfVar3 = &local_58;
                    /* catch() { ... } // from try @ 00b306dc with catch @ 00b31ac8 */
    uVar4 = 3;
                    /* catch() { ... } // from try @ 00b306f0 with catch @ 00b31ad0 */
    local_4c = param_3[3];
    local_58 = fVar8;
    local_50 = fVar6;
  }
                    /* catch() { ... } // from try @ 00b30754 with catch @ 00b31b38 */
  Init(param_1,this,pfVar3,uVar4);
  uVar4 = 1;
LAB_00b31b44:
  if (lVar1 == local_48) {
    return uVar4;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}

