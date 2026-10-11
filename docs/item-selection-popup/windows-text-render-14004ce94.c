void FUN_14004ce94(longlong param_1,int *param_2)

{
  int iVar1;
  undefined4 uVar2;
  undefined4 uVar3;
  longlong lVar4;
  float fVar5;
  float fVar6;
  float fVar7;
  float local_58;
  float local_54;

  if ((0.0 < **(float **)(param_1 + 0xf8)) && (**(int **)(param_1 + 0x138) != 0)) {
    if (*param_2 == 0) {
      *param_2 = 3;
      param_2[4] = 0;
      param_2[5] = 0;
      if (*(longlong *)(param_2 + 0x10) != 0) {
        FUN_14000b018();
      }
    }
    fVar6 = (float)param_2[5] + (*(float **)(param_1 + 0xd8))[1];
    fVar7 = (float)param_2[4] + **(float **)(param_1 + 0xd8);
    if ((-*(float *)(*(longlong *)(param_1 + 0xe0) + 4) <= fVar6) &&
       (fVar5 = (float)FUN_140089f08(), fVar6 <= fVar5)) {
      if (**(float **)(param_1 + 0x130) != 0.0) {
        FUN_14007c460(&DAT_140409480,0);
        FUN_140089690();
        local_58 = fVar7;
        local_54 = fVar6;
        FUN_140089a68(**(undefined4 **)(param_1 + 0x130),&local_58);
        fVar7 = fVar7 - fVar7;
        fVar6 = fVar6 - fVar6;
      }
      fVar5 = **(float **)(param_1 + 0xf8);
      if ((**(int **)(param_1 + 0x140) != 0) && (0.5 <= fVar5)) {
        fVar5 = 0.5;
      }
      uVar2 = FUN_1400905d4(**(undefined4 **)(param_1 + 0xe8),**(undefined4 **)(param_1 + 0xf0),
                            fVar5);
      if (**(int **)(param_1 + 0x120) == 0) {
        if (*(longlong *)(param_1 + 0x148) != 0) {
          iVar1 = **(int **)(param_1 + 0x118);
          lVar4 = FUN_1400a2050();
          uVar3 = FUN_1400905d4(**(undefined4 **)(param_1 + 0x148),0xffffffff,fVar5);
          FUN_14005e42c((longlong)iVar1 * 400 + 0x3a0 + lVar4,fVar7 + 2.0,fVar6 + 2.0,
                        *(undefined8 *)(param_1 + 0x100),**(undefined4 **)(param_1 + 0x108),uVar3,0,
                        0);
        }
        iVar1 = **(int **)(param_1 + 0x118);
        lVar4 = FUN_1400a2050();
        FUN_14005ddc8(lVar4 + 0x3a0 + (longlong)iVar1 * 400,fVar7,fVar6,
                      *(undefined8 *)(param_1 + 0x100),**(undefined4 **)(param_1 + 0x108),uVar2,0,0)
        ;
      }
      else if (**(int **)(param_1 + 0x120) == 1) {
        local_58 = fVar7;
        local_54 = fVar6;
        FUN_14004d2a4(param_1,&local_58,uVar2);
      }
      if (**(float **)(param_1 + 0x130) != 0.0) {
        FUN_14007c460(&DAT_140409480,0);
        glPopMatrix();
      }
    }
  }
  return;
}
