/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Volcano::Update() */

void __thiscall Background_Volcano::Update(Background_Volcano *this)

{
  bool bVar1;
  long lVar2;
  ulong uVar3;
  int iVar4;
  long lVar5;
  long lVar6;
  undefined4 uVar7;
  ulong uVar8;
  ulong uVar9;
  float fVar10;
  undefined4 uVar11;
  float fVar12;
  float local_f8;
  float local_f0;
  float local_e8;
  float local_e0;
  float local_d8;
  float local_d0;
  float local_c8;
  float local_c0;
  float local_b8;
  float local_b0;
  float local_a8;
  float local_a0;
  float local_98;
  float local_90;
  float local_88;
  float local_80;

  lVar2 = ___stack_chk_guard;
  Background_Customizable::Update((Background_Customizable *)this);
  fVar12 = *(float *)(*(long *)(this + 0x220) + 0x444) + *(float *)(this + 0x26c);
  *(float *)(this + 0x26c) = fVar12;
  *(float *)(this + 0x270) = *(float *)(*(long *)(this + 0x220) + 0x448) + *(float *)(this + 0x270);
  if (fVar12 < 25.0) {
LAB_00c0680c:
    if ((25.0 <= fVar12) || (fVar12 <= -25.0)) {
      GetScreenRect();
      if ((fVar12 <= (local_a0 - local_a8) + -25.0) ||
         (fVar12 = *(float *)(this + 0x26c), GetScreenRect(), (local_b0 - local_b8) + 25.0 <= fVar12
         )) {
        fVar12 = *(float *)(this + 0x26c);
        if (0.0 <= fVar12) {
          GetScreenRect();
          if (fVar12 <= local_e0 - local_e8) goto LAB_00c0693c;
          fVar10 = *(float *)(this + 0x26c);
          GetScreenRect();
          fVar10 = fVar10 - (local_f0 - local_f8);
        }
        else {
          GetScreenRect();
          fVar10 = (local_d0 - local_d8) + *(float *)(this + 0x26c);
        }
        bVar1 = false;
        uVar7 = 0;
        fVar12 = 0.0;
        *(float *)(this + 0x26c) = fVar10;
        goto LAB_00c06948;
      }
      fVar12 = *(float *)(this + 0x26c);
      GetScreenRect();
      uVar7 = *(undefined4 *)(this + 0x270);
      fVar12 = fVar12 - (local_c0 - local_c8);
    }
    else {
      GetScreenRect();
      uVar7 = *(undefined4 *)(this + 0x270);
      fVar12 = (local_90 - local_98) + *(float *)(this + 0x26c);
    }
    bVar1 = true;
  }
  else {
    GetScreenRect();
    if ((local_80 - local_88) + -25.0 < fVar12) {
      fVar12 = *(float *)(this + 0x26c);
      goto LAB_00c0680c;
    }
LAB_00c0693c:
    fVar12 = 0.0;
    uVar7 = 0;
    bVar1 = false;
  }
LAB_00c06948:
  lVar5 = *(long *)(this + 0x278);
  if (*(long *)(this + 0x280) != lVar5) {
    uVar3 = 1;
    uVar9 = 0;
    do {
      uVar8 = uVar3;
      Background_Customizable::RenderObject::Update((RenderObject *)(lVar5 + uVar9 * 0x428));
      Background_Customizable::RenderObject::ViewPortWrapCheck
                ((RenderObject *)(*(long *)(this + 0x278) + uVar9 * 0x428));
      iVar4 = Random(1000);
      if ((iVar4 == 0) &&
         (lVar5 = *(long *)(this + 0x278), *(float *)(lVar5 + uVar9 * 0x428 + 0xc) < -100.0)) {
        if (bVar1) {
          iVar4 = Random(2);
          lVar5 = *(long *)(this + 0x278);
          if (iVar4 != 0) goto LAB_00c069d8;
          lVar6 = lVar5 + uVar9 * 0x428;
          *(float *)(lVar6 + 8) = fVar12;
          *(undefined4 *)(lVar6 + 0xc) = uVar7;
        }
        else {
LAB_00c069d8:
          lVar6 = lVar5 + uVar9 * 0x428;
          *(undefined4 *)(lVar6 + 8) = *(undefined4 *)(this + 0x26c);
          *(undefined4 *)(lVar6 + 0xc) = *(undefined4 *)(this + 0x270);
        }
        lVar5 = lVar5 + uVar9 * 0x428;
        *(undefined4 *)(lVar5 + 0x310) = 0;
        uVar11 = RandomRangeFloat(-100.0,100.0);
        *(undefined4 *)(lVar5 + 0x30) = uVar11;
        *(undefined4 *)(lVar5 + 0x34) = 0xc2c80000;
      }
      lVar5 = *(long *)(this + 0x278);
      uVar3 = (ulong)((int)uVar8 + 1);
      uVar9 = uVar8;
    } while (uVar8 < (ulong)((*(long *)(this + 0x280) - lVar5 >> 3) * 0x133f84cfe133f84d));
  }
  if (___stack_chk_guard == lVar2) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}
