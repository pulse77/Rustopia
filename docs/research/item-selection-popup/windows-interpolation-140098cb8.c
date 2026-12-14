void FUN_140098cb8(undefined4 *param_1,int *param_2,int *param_3,float param_4,int param_5)

{
  float fVar1;
  float fVar2;
  float fVar3;
  float fVar4;
  float fVar5;
  bool bVar6;
  bool bVar7;
  int iVar8;
  undefined4 uVar9;
  float fVar10;

  bVar6 = false;
  if (param_5 == 0) goto LAB_140098d6a;
  bVar7 = false;
  if (param_5 == 1) {
LAB_140098d49:
    bVar6 = bVar7;
    param_4 = (3.0 - (param_4 + param_4)) * param_4 * param_4;
  }
  else {
    if (param_5 == 2) {
      param_4 = 1.0 - (1.0 - param_4) * (1.0 - param_4);
      goto LAB_140098d6a;
    }
    if (param_5 == 3) {
      param_4 = param_4 * param_4;
      goto LAB_140098d6a;
    }
    if (param_5 == 4) {
      param_4 = 1.0 - param_4;
      param_4 = 1.0 - param_4 * param_4 * param_4 * param_4;
      goto LAB_140098d6a;
    }
    if (param_5 == 5) {
      fVar10 = param_4 * param_4 * param_4;
    }
    else {
      if (param_5 != 6) {
        if (param_5 != 7) {
          if (param_5 == 8) {
            bVar6 = true;
          }
          else {
            FUN_140006740("Unknown interpolation type");
          }
          goto LAB_140098d6a;
        }
        bVar7 = true;
        goto LAB_140098d49;
      }
      if (0.36363637 <= param_4) {
        if (0.72727275 <= param_4) {
          if (0.90909094 <= param_4) {
            param_4 = (param_4 + -0.95454544) * 7.5625 * (param_4 + -0.95454544) + 0.984375;
          }
          else {
            param_4 = (param_4 + -0.8181818) * 7.5625 * (param_4 + -0.8181818) + 0.9375;
          }
        }
        else {
          param_4 = (param_4 + -0.54545456) * 7.5625 * (param_4 + -0.54545456) + 0.75;
        }
        goto LAB_140098d6a;
      }
      fVar10 = param_4 * 7.5625;
    }
    param_4 = param_4 * fVar10;
  }
LAB_140098d6a:
  iVar8 = *param_2;
  if (iVar8 == 1) {
    if (*param_3 == 0) {
      *param_3 = 1;
      param_3[4] = 0;
      if (*(longlong *)(param_3 + 0x10) != 0) {
        FUN_14000b018(*(longlong *)(param_3 + 0x10),param_3);
      }
    }
    if (*param_2 == 0) {
      *param_2 = 1;
      param_2[4] = 0;
      if (*(longlong *)(param_2 + 0x10) != 0) {
        FUN_14000b018(*(longlong *)(param_2 + 0x10),param_2);
      }
    }
    fVar10 = (float)param_3[4];
    fVar1 = (float)param_2[4];
    fVar2 = (float)param_2[4];
    *param_1 = 1;
    param_1[4] = (fVar10 - fVar1) * param_4 + fVar2;
  }
  else if (iVar8 == 3) {
    if (*param_3 == 0) {
      *param_3 = 3;
      param_3[4] = 0;
      param_3[5] = 0;
      if (*(longlong *)(param_3 + 0x10) != 0) {
        FUN_14000b018(*(longlong *)(param_3 + 0x10),param_3);
      }
    }
    fVar10 = (float)param_3[4];
    fVar1 = (float)param_3[5];
    fVar2 = (float)param_2[4];
    fVar3 = (float)param_2[5];
    if (*param_2 == 0) {
      *param_2 = 3;
      param_2[4] = 0;
      param_2[5] = 0;
      if (*(longlong *)(param_2 + 0x10) != 0) {
        FUN_14000b018(*(longlong *)(param_2 + 0x10),param_2);
      }
    }
    fVar4 = (float)param_2[4];
    fVar5 = (float)param_2[5];
    *param_1 = 3;
    param_1[4] = (fVar10 - fVar2) * param_4 + fVar4;
    param_1[5] = (fVar1 - fVar3) * param_4 + fVar5;
  }
  else {
    if (iVar8 == 5) {
      uVar9 = 5;
      if (bVar6) {
        if (*param_3 == 0) {
          *param_3 = 5;
          param_3[4] = 0;
          if (*(longlong *)(param_3 + 0x10) != 0) {
            FUN_14000b018(*(longlong *)(param_3 + 0x10),param_3);
          }
        }
        if (*param_2 == 0) {
          *param_2 = 5;
          param_2[4] = 0;
          if (*(longlong *)(param_2 + 0x10) != 0) {
            FUN_14000b018(*(longlong *)(param_2 + 0x10),param_2);
          }
        }
        iVar8 = FUN_140090504(param_2[4],param_3[4],param_4);
      }
      else {
        if (*param_3 == 0) {
          *param_3 = 5;
          param_3[4] = 0;
          if (*(longlong *)(param_3 + 0x10) != 0) {
            FUN_14000b018(*(longlong *)(param_3 + 0x10),param_3);
          }
        }
        if (*param_2 == 0) {
          *param_2 = 5;
          param_2[4] = 0;
          if (*(longlong *)(param_2 + 0x10) != 0) {
            FUN_14000b018(*(longlong *)(param_2 + 0x10),param_2);
          }
        }
        iVar8 = (int)(longlong)
                     (((float)(uint)param_3[4] - (float)(uint)param_2[4]) * param_4 +
                     (float)(uint)param_2[4]);
      }
    }
    else {
      if (iVar8 != 9) {
        FUN_140006740("Interpolate: Don\'t handle this combination yet");
        return;
      }
      uVar9 = 9;
      if (*param_3 == 0) {
        *param_3 = 9;
        param_3[4] = 0;
        if (*(longlong *)(param_3 + 0x10) != 0) {
          FUN_14000b018(*(longlong *)(param_3 + 0x10),param_3);
        }
      }
      if (*param_2 == 0) {
        *param_2 = 9;
        param_2[4] = 0;
        if (*(longlong *)(param_2 + 0x10) != 0) {
          FUN_14000b018(*(longlong *)(param_2 + 0x10),param_2);
        }
      }
      iVar8 = (int)(((float)param_3[4] - (float)param_2[4]) * param_4 + (float)param_2[4]);
    }
    *param_1 = uVar9;
    param_1[4] = iVar8;
  }
  if (*(longlong *)(param_1 + 0x10) != 0) {
    FUN_14000b018(*(longlong *)(param_1 + 0x10),param_1);
  }
  return;
}
