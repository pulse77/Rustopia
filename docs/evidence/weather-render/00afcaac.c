/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Night::Render(CL_Vec2<float>, float) */

void __thiscall Background_Night::Render(float param_1,Background_Night *this,float *param_3)

{
  long lVar1;
  int iVar2;
  undefined4 uVar3;
  undefined4 uVar4;
  int iVar5;
  undefined4 uVar6;
  undefined4 uVar7;
  long lVar8;
  undefined8 uVar9;
  long lVar10;
  float fVar11;
  float fVar12;
  float fVar13;
  float fVar14;
  float fVar15;
  float fVar16;
  float fVar17;
  CL_Rectf aCStack_118 [16];
  undefined8 local_108;
  float local_100;
  float fStack_fc;
  undefined8 local_f8;
  undefined4 local_f0;
  undefined4 local_ec;
  undefined8 local_e8;
  float local_e0;
  float fStack_dc;
  float local_d8;
  float fStack_d4;
  CL_Rectf aCStack_d0 [16];
  CL_Rectf aCStack_c0 [16];
  CL_Rectf aCStack_b0 [16];
  float local_a0;
  float fStack_9c;
  long local_98;

  lVar8 = ___stack_chk_guard;
  local_98 = ___stack_chk_guard;
  fVar11 = *(float *)(this + 0x20);
  fVar14 = *(float *)(this + 0x24);
  uVar6 = 0x202000ff;
  if (*(int *)(this + 0x9c) == 0x11) {
    GetScreenRect();
    DrawFilledRect(aCStack_c0,0x6a0100ff);
    uVar9 = 0xffff00ff;
  }
  else if (*(int *)(this + 0x9c) == 0x10) {
    GetScreenRect();
    DrawFilledRect(aCStack_b0,0xc0100ff);
    uVar9 = 0x20ff00ff;
  }
  else {
    GetScreenRect();
    DrawFilledRect(aCStack_d0,0x122c8ff);
    uVar9 = 0xffffffff;
  }
  local_d8 = fVar11 * 0.03125;
  fStack_d4 = fVar14 / 38.0;
  Surface::BlitScaled(0,(fVar14 / 38.0) * -1.5,0,this + 0x198,&local_d8,0,uVar9,0);
  if (param_1 <= 0.1) {
    if (*(int *)(this + 0x9c) == 2) {
      local_e0 = (*(float *)(this + 0x20) / 161.0) / 6.0;
      local_e8 = 0;
      fStack_dc = local_e0;
      SurfaceAnim::BlitScaledAnim
                ((SurfaceAnim *)(*(float *)(this + 0x20) * 0.1),*(float *)(this + 0x24) * 0.1,0,
                 this + 0xb0,0,0,&local_e0,0,0xffffffff,&local_e8,0,0,0,0);
    }
    else {
      RenderComet(this,param_1);
    }
  }
  else {
    lVar10 = -0x15e0;
    do {
      lVar1 = *(long *)(this + 0x1f8) + lVar10;
      iVar5 = *(int *)(lVar1 + 0x15e0);
      if (iVar5 - 1U < 7) {
        local_f0 = *(undefined4 *)(lVar1 + 0x15f0);
        local_ec = *(undefined4 *)(lVar1 + 0x15f0);
        iVar2 = iVar5 + 3;
        if (-1 < iVar5) {
          iVar2 = iVar5;
        }
        local_f8 = 0;
        SurfaceAnim::BlitRotatedAnim
                  (*(undefined4 *)(lVar1 + 0x15e4),*(undefined4 *)(lVar1 + 0x15e8),
                   *(undefined4 *)(lVar1 + 0x15ec),this + 0x120,iVar5 % 4,iVar2 >> 2,&local_f0,1,
                   *(undefined4 *)(lVar1 + 0x15f8),&local_f8,0,0,0);
      }
      lVar10 = lVar10 + 0x1c;
    } while (lVar10 != 0);
    if (*(int *)(this + 0x9c) == 2) {
      local_100 = (*(float *)(this + 0x20) / 161.0) / 6.0;
      local_108 = 0;
      fStack_fc = local_100;
      SurfaceAnim::BlitScaledAnim
                ((SurfaceAnim *)(*(float *)(this + 0x20) * 0.1),*(float *)(this + 0x24) * 0.1,0,
                 this + 0xb0,0,0,&local_100,0,0xffffffff,&local_108,0,0,0,0);
    }
    else {
      RenderComet(this,param_1);
    }
    fVar12 = *param_3;
    fVar16 = *(float *)(this + 0x20);
    fVar14 = *(float *)(this + 0x24);
    fVar13 = *(float *)(this + 0x28);
    fVar17 = fVar16 * 0.001953125;
    uVar7 = 0xa2800ff;
    fVar11 = (float)(int)(fVar12 * -0.2 * fVar13);
    do {
      fVar15 = fVar11;
      fVar11 = fVar17 * 512.0 + fVar15;
    } while (fVar11 < 0.0);
    if (fVar15 <= fVar16) {
      do {
        uVar3 = uVar6;
        if (*(int *)(this + 0x9c) != 0x11) {
          uVar3 = 0xff;
        }
        uVar4 = uVar7;
        if (*(int *)(this + 0x9c) != 0x10) {
          uVar4 = uVar3;
        }
        local_a0 = fVar17;
        fStack_9c = fVar17;
        Surface::BlitScaled(fVar15,fVar14 + 2.0 + fVar17 * -46.0,0,*(undefined8 *)(this + 400),
                            &local_a0,4,uVar4,0);
        fVar15 = fVar17 * 512.0 + fVar15;
      } while (fVar15 <= fVar16);
      fVar12 = *param_3;
      fVar16 = *(float *)(this + 0x20);
      fVar14 = *(float *)(this + 0x24);
      fVar13 = *(float *)(this + 0x28);
    }
    fVar17 = fVar16 * 0.001953125;
    fVar11 = (float)(int)(fVar12 * -0.4 * fVar13);
    do {
      fVar15 = fVar11;
      fVar11 = fVar17 * 512.0 + fVar15;
    } while (fVar11 < 0.0);
    if (fVar15 <= fVar16) {
      do {
        uVar3 = uVar6;
        if (*(int *)(this + 0x9c) != 0x11) {
          uVar3 = 0xff;
        }
        uVar4 = uVar7;
        if (*(int *)(this + 0x9c) != 0x10) {
          uVar4 = uVar3;
        }
        local_a0 = fVar17;
        fStack_9c = fVar17;
        Surface::BlitScaled(fVar15,fVar14 + 2.0 + fVar17 * 60.0,0,*(long *)(this + 400) + 0x60,
                            &local_a0,4,uVar4,0);
        fVar15 = fVar17 * 512.0 + fVar15;
      } while (fVar15 <= fVar16);
      fVar12 = *param_3;
      fVar16 = *(float *)(this + 0x20);
      fVar14 = *(float *)(this + 0x24);
      fVar13 = *(float *)(this + 0x28);
    }
    fVar17 = fVar16 * 0.001953125;
    fVar11 = (float)(int)(fVar12 * -0.6 * fVar13);
    do {
      fVar12 = fVar11;
      fVar11 = fVar17 * 512.0 + fVar12;
    } while (fVar11 < 0.0);
    if (fVar12 <= fVar16) {
      do {
        uVar3 = uVar6;
        if (*(int *)(this + 0x9c) != 0x11) {
          uVar3 = 0xff;
        }
        uVar4 = uVar7;
        if (*(int *)(this + 0x9c) != 0x10) {
          uVar4 = uVar3;
        }
        local_a0 = fVar17;
        fStack_9c = fVar17;
        Surface::BlitScaled(fVar12,fVar14 + 2.0,0,*(long *)(this + 400) + 0xc0,&local_a0,4,uVar4,0);
        fVar12 = fVar17 * 512.0 + fVar12;
      } while (fVar12 <= fVar16);
    }
    if (0 < (int)(*(float *)(this + 0x1c) * 255.0)) {
      GetScreenRect();
      DrawFilledRect(aCStack_118,(int)(*(float *)(this + 0x1c) * 255.0) - 0x100);
      lVar10 = GetBaseApp();
      *(float *)(this + 0x1c) = *(float *)(this + 0x1c) + (float)*(int *)(lVar10 + 0x308) / -1000.0;
    }
  }
  if (lVar8 == local_98) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}
