
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Desert::DrawHill(int, CL_Vec2<float>) */

void __thiscall Background_Desert::DrawHill(Background_Desert *this,int param_1,float *param_3)

{
  long lVar1;
  float *pfVar2;
  undefined8 uVar3;
  undefined4 *puVar4;
  float fVar5;
  float fVar6;
  float fVar7;
  float fVar8;
  float fVar9;
  float fVar10;
  float fVar11;
  float fVar12;
  undefined4 local_c0;
  undefined4 uStack_bc;
  float local_b8;
  float fStack_b4;
  undefined4 local_b0;
  undefined4 uStack_ac;
  float local_a8;
  float fStack_a4;
  float local_a0;
  float fStack_9c;
  long local_98;
  
  lVar1 = ___stack_chk_guard;
  local_98 = ___stack_chk_guard;
  fVar11 = *(float *)(this + 0x20);
  fVar12 = fVar11 * 0.001953125;
  fVar8 = (float)(int)((float)(param_1 + 1) * -0.2 * *param_3 * *(float *)(this + 0x28));
  do {
    fVar10 = fVar8;
    fVar8 = fVar12 * 512.0 + fVar10;
  } while (fVar8 < 0.0);
  fVar8 = *(float *)(this + 0x24) + 2.0;
  if (param_1 == 0) {
    fVar9 = -36.0;
  }
  else {
    if (param_1 != 1) {
      fVar8 = fVar8 - (float)((2 - param_1) * 0x16) * fVar12;
      fVar9 = 1.0;
      goto LAB_00afeee8;
    }
    fVar9 = 30.0;
  }
  fVar9 = fVar12 * fVar9;
LAB_00afeee8:
  if (fVar10 <= fVar11) {
    do {
      local_a0 = fVar12;
      fStack_9c = fVar12;
      Surface::BlitScaled(fVar10,fVar8 + fVar9,0,*(long *)(this + 0x180) + (long)param_1 * 0x60,
                          &local_a0,4,0xffffffff,0);
      if (param_1 == 0) {
        local_a8 = fVar12 * 0.5;
        fStack_a4 = fVar12 * 0.5;
        fVar6 = (float)SinPulseByMS(11000);
        local_b0 = 0x3f19999a;
        uStack_ac = 0x3f800000;
        pfVar2 = &local_a8;
        fVar5 = fVar6 * -6.0 + 195.0;
        uVar3 = 0xff;
        puVar4 = &local_b0;
        fVar7 = fVar12 * 60.0;
        fVar6 = fVar12 * -228.0;
LAB_00aff02c:
        Surface::BlitRotated
                  (fVar7 + fVar10,fVar8 + fVar9 + fVar6,fVar5,this + 0x188,pfVar2,1,uVar3,puVar4,0);
      }
      else if (param_1 == 1) {
        local_b8 = fVar12;
        fStack_b4 = fVar12;
        fVar5 = (float)SinPulseByMS(0x1d4c);
        local_c0 = 0x3f19999a;
        uStack_bc = 0x3f800000;
        fVar5 = fVar5 * 5.0;
        pfVar2 = &local_b8;
        uVar3 = 0xffffffff;
        puVar4 = &local_c0;
        fVar7 = fVar12 * 490.0;
        fVar6 = fVar12 * -236.0;
        goto LAB_00aff02c;
      }
      fVar10 = fVar12 * 512.0 + fVar10;
    } while (fVar10 <= fVar11);
  }
  if (lVar1 == local_98) {
                    /* catch() { ... } // from try @ 00afaa48 with catch @ 00aff058 */
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}

