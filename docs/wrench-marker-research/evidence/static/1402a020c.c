
void FUN_1402a020c(undefined8 param_1,float *param_2,undefined8 param_3)

{
  float fVar1;
  float fVar2;
  float fVar3;
  int iVar4;
  int iVar5;
  longlong local_res10;
  
  fVar1 = param_2[2];
  DAT_14050be48 = DAT_14050be48 + 3.0;
  fVar2 = param_2[1];
  fVar3 = param_2[3];
  for (iVar5 = (int)(*param_2 * 0.03125); iVar4 = (int)(fVar2 * 0.03125),
      iVar5 <= (int)((fVar1 - 1.0) * 0.03125); iVar5 = iVar5 + 1) {
    for (; iVar4 <= (int)((fVar3 - 1.0) * 0.03125); iVar4 = iVar4 + 1) {
      local_res10 = FUN_14029f354(param_1,iVar5,iVar4);
      if (local_res10 != 0) {
        FUN_14029dc4c(param_3,&local_res10);
      }
    }
  }
  return;
}


