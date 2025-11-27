; ModuleID = 'sha.c'
source_filename = "sha.c"
target datalayout = "e-m:o-i64:64-i128:128-n32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

%struct.SHA_INFO = type { [5 x i64], i64, i64, [16 x i64] }

@.str = private unnamed_addr constant [31 x i8] c"%08lx %08lx %08lx %08lx %08lx\0A\00", align 1
@__stdinp = external global ptr, align 8
@.str.1 = private unnamed_addr constant [3 x i8] c"rb\00", align 1
@.str.2 = private unnamed_addr constant [30 x i8] c"error opening %s for reading\0A\00", align 1

; Function Attrs: noinline nounwind optnone ssp uwtable(sync)
define void @sha_init(ptr noundef %0) #0 {
  %2 = alloca ptr, align 8
  store ptr %0, ptr %2, align 8
  %3 = load ptr, ptr %2, align 8
  %4 = getelementptr inbounds %struct.SHA_INFO, ptr %3, i32 0, i32 0
  %5 = getelementptr inbounds [5 x i64], ptr %4, i64 0, i64 0
  store i64 1732584193, ptr %5, align 8
  %6 = load ptr, ptr %2, align 8
  %7 = getelementptr inbounds %struct.SHA_INFO, ptr %6, i32 0, i32 0
  %8 = getelementptr inbounds [5 x i64], ptr %7, i64 0, i64 1
  store i64 4023233417, ptr %8, align 8
  %9 = load ptr, ptr %2, align 8
  %10 = getelementptr inbounds %struct.SHA_INFO, ptr %9, i32 0, i32 0
  %11 = getelementptr inbounds [5 x i64], ptr %10, i64 0, i64 2
  store i64 2562383102, ptr %11, align 8
  %12 = load ptr, ptr %2, align 8
  %13 = getelementptr inbounds %struct.SHA_INFO, ptr %12, i32 0, i32 0
  %14 = getelementptr inbounds [5 x i64], ptr %13, i64 0, i64 3
  store i64 271733878, ptr %14, align 8
  %15 = load ptr, ptr %2, align 8
  %16 = getelementptr inbounds %struct.SHA_INFO, ptr %15, i32 0, i32 0
  %17 = getelementptr inbounds [5 x i64], ptr %16, i64 0, i64 4
  store i64 3285377520, ptr %17, align 8
  %18 = load ptr, ptr %2, align 8
  %19 = getelementptr inbounds %struct.SHA_INFO, ptr %18, i32 0, i32 1
  store i64 0, ptr %19, align 8
  %20 = load ptr, ptr %2, align 8
  %21 = getelementptr inbounds %struct.SHA_INFO, ptr %20, i32 0, i32 2
  store i64 0, ptr %21, align 8
  ret void
}

; Function Attrs: noinline nounwind optnone ssp uwtable(sync)
define void @sha_update(ptr noundef %0, ptr noundef %1, i32 noundef %2) #0 {
  %4 = alloca ptr, align 8
  %5 = alloca ptr, align 8
  %6 = alloca i32, align 4
  store ptr %0, ptr %4, align 8
  store ptr %1, ptr %5, align 8
  store i32 %2, ptr %6, align 4
  %7 = load ptr, ptr %4, align 8
  %8 = getelementptr inbounds %struct.SHA_INFO, ptr %7, i32 0, i32 1
  %9 = load i64, ptr %8, align 8
  %10 = load i32, ptr %6, align 4
  %11 = sext i32 %10 to i64
  %12 = shl i64 %11, 3
  %13 = add i64 %9, %12
  %14 = load ptr, ptr %4, align 8
  %15 = getelementptr inbounds %struct.SHA_INFO, ptr %14, i32 0, i32 1
  %16 = load i64, ptr %15, align 8
  %17 = icmp ult i64 %13, %16
  br i1 %17, label %18, label %23

18:                                               ; preds = %3
  %19 = load ptr, ptr %4, align 8
  %20 = getelementptr inbounds %struct.SHA_INFO, ptr %19, i32 0, i32 2
  %21 = load i64, ptr %20, align 8
  %22 = add i64 %21, 1
  store i64 %22, ptr %20, align 8
  br label %23

23:                                               ; preds = %18, %3
  %24 = load i32, ptr %6, align 4
  %25 = sext i32 %24 to i64
  %26 = shl i64 %25, 3
  %27 = load ptr, ptr %4, align 8
  %28 = getelementptr inbounds %struct.SHA_INFO, ptr %27, i32 0, i32 1
  %29 = load i64, ptr %28, align 8
  %30 = add i64 %29, %26
  store i64 %30, ptr %28, align 8
  %31 = load i32, ptr %6, align 4
  %32 = sext i32 %31 to i64
  %33 = lshr i64 %32, 29
  %34 = load ptr, ptr %4, align 8
  %35 = getelementptr inbounds %struct.SHA_INFO, ptr %34, i32 0, i32 2
  %36 = load i64, ptr %35, align 8
  %37 = add i64 %36, %33
  store i64 %37, ptr %35, align 8
  br label %38

38:                                               ; preds = %41, %23
  %39 = load i32, ptr %6, align 4
  %40 = icmp sge i32 %39, 64
  br i1 %40, label %41, label %59

41:                                               ; preds = %38
  %42 = load ptr, ptr %4, align 8
  %43 = getelementptr inbounds %struct.SHA_INFO, ptr %42, i32 0, i32 3
  %44 = getelementptr inbounds [16 x i64], ptr %43, i64 0, i64 0
  %45 = load ptr, ptr %5, align 8
  %46 = load ptr, ptr %4, align 8
  %47 = getelementptr inbounds %struct.SHA_INFO, ptr %46, i32 0, i32 3
  %48 = getelementptr inbounds [16 x i64], ptr %47, i64 0, i64 0
  %49 = call i64 @llvm.objectsize.i64.p0(ptr %48, i1 false, i1 true, i1 false)
  %50 = call ptr @__memcpy_chk(ptr noundef %44, ptr noundef %45, i64 noundef 64, i64 noundef %49) #4
  %51 = load ptr, ptr %4, align 8
  %52 = getelementptr inbounds %struct.SHA_INFO, ptr %51, i32 0, i32 3
  %53 = getelementptr inbounds [16 x i64], ptr %52, i64 0, i64 0
  call void @byte_reverse(ptr noundef %53, i32 noundef 64)
  %54 = load ptr, ptr %4, align 8
  call void @sha_transform(ptr noundef %54)
  %55 = load ptr, ptr %5, align 8
  %56 = getelementptr inbounds i8, ptr %55, i64 64
  store ptr %56, ptr %5, align 8
  %57 = load i32, ptr %6, align 4
  %58 = sub nsw i32 %57, 64
  store i32 %58, ptr %6, align 4
  br label %38, !llvm.loop !6

59:                                               ; preds = %38
  %60 = load ptr, ptr %4, align 8
  %61 = getelementptr inbounds %struct.SHA_INFO, ptr %60, i32 0, i32 3
  %62 = getelementptr inbounds [16 x i64], ptr %61, i64 0, i64 0
  %63 = load ptr, ptr %5, align 8
  %64 = load i32, ptr %6, align 4
  %65 = sext i32 %64 to i64
  %66 = load ptr, ptr %4, align 8
  %67 = getelementptr inbounds %struct.SHA_INFO, ptr %66, i32 0, i32 3
  %68 = getelementptr inbounds [16 x i64], ptr %67, i64 0, i64 0
  %69 = call i64 @llvm.objectsize.i64.p0(ptr %68, i1 false, i1 true, i1 false)
  %70 = call ptr @__memcpy_chk(ptr noundef %62, ptr noundef %63, i64 noundef %65, i64 noundef %69) #4
  ret void
}

; Function Attrs: nounwind
declare ptr @__memcpy_chk(ptr noundef, ptr noundef, i64 noundef, i64 noundef) #1

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare i64 @llvm.objectsize.i64.p0(ptr, i1 immarg, i1 immarg, i1 immarg) #2

; Function Attrs: noinline nounwind optnone ssp uwtable(sync)
define internal void @byte_reverse(ptr noundef %0, i32 noundef %1) #0 {
  %3 = alloca ptr, align 8
  %4 = alloca i32, align 4
  %5 = alloca i32, align 4
  %6 = alloca [4 x i8], align 1
  %7 = alloca ptr, align 8
  store ptr %0, ptr %3, align 8
  store i32 %1, ptr %4, align 4
  %8 = load i32, ptr %4, align 4
  %9 = sext i32 %8 to i64
  %10 = udiv i64 %9, 8
  %11 = trunc i64 %10 to i32
  store i32 %11, ptr %4, align 4
  %12 = load ptr, ptr %3, align 8
  store ptr %12, ptr %7, align 8
  store i32 0, ptr %5, align 4
  br label %13

13:                                               ; preds = %52, %2
  %14 = load i32, ptr %5, align 4
  %15 = load i32, ptr %4, align 4
  %16 = icmp slt i32 %14, %15
  br i1 %16, label %17, label %55

17:                                               ; preds = %13
  %18 = load ptr, ptr %7, align 8
  %19 = getelementptr inbounds i8, ptr %18, i64 0
  %20 = load i8, ptr %19, align 1
  %21 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  store i8 %20, ptr %21, align 1
  %22 = load ptr, ptr %7, align 8
  %23 = getelementptr inbounds i8, ptr %22, i64 1
  %24 = load i8, ptr %23, align 1
  %25 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 1
  store i8 %24, ptr %25, align 1
  %26 = load ptr, ptr %7, align 8
  %27 = getelementptr inbounds i8, ptr %26, i64 2
  %28 = load i8, ptr %27, align 1
  %29 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 2
  store i8 %28, ptr %29, align 1
  %30 = load ptr, ptr %7, align 8
  %31 = getelementptr inbounds i8, ptr %30, i64 3
  %32 = load i8, ptr %31, align 1
  %33 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 3
  store i8 %32, ptr %33, align 1
  %34 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 3
  %35 = load i8, ptr %34, align 1
  %36 = load ptr, ptr %7, align 8
  %37 = getelementptr inbounds i8, ptr %36, i64 0
  store i8 %35, ptr %37, align 1
  %38 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 2
  %39 = load i8, ptr %38, align 1
  %40 = load ptr, ptr %7, align 8
  %41 = getelementptr inbounds i8, ptr %40, i64 1
  store i8 %39, ptr %41, align 1
  %42 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 1
  %43 = load i8, ptr %42, align 1
  %44 = load ptr, ptr %7, align 8
  %45 = getelementptr inbounds i8, ptr %44, i64 2
  store i8 %43, ptr %45, align 1
  %46 = getelementptr inbounds [4 x i8], ptr %6, i64 0, i64 0
  %47 = load i8, ptr %46, align 1
  %48 = load ptr, ptr %7, align 8
  %49 = getelementptr inbounds i8, ptr %48, i64 3
  store i8 %47, ptr %49, align 1
  %50 = load ptr, ptr %7, align 8
  %51 = getelementptr inbounds i8, ptr %50, i64 8
  store ptr %51, ptr %7, align 8
  br label %52

52:                                               ; preds = %17
  %53 = load i32, ptr %5, align 4
  %54 = add nsw i32 %53, 1
  store i32 %54, ptr %5, align 4
  br label %13, !llvm.loop !8

55:                                               ; preds = %13
  ret void
}

; Function Attrs: noinline nounwind optnone ssp uwtable(sync)
define internal void @sha_transform(ptr noundef %0) #0 {
  %2 = alloca ptr, align 8
  %3 = alloca i32, align 4
  %4 = alloca i64, align 8
  %5 = alloca i64, align 8
  %6 = alloca i64, align 8
  %7 = alloca i64, align 8
  %8 = alloca i64, align 8
  %9 = alloca i64, align 8
  %10 = alloca [80 x i64], align 8
  store ptr %0, ptr %2, align 8
  store i32 0, ptr %3, align 4
  br label %11

11:                                               ; preds = %24, %1
  %12 = load i32, ptr %3, align 4
  %13 = icmp slt i32 %12, 16
  br i1 %13, label %14, label %27

14:                                               ; preds = %11
  %15 = load ptr, ptr %2, align 8
  %16 = getelementptr inbounds %struct.SHA_INFO, ptr %15, i32 0, i32 3
  %17 = load i32, ptr %3, align 4
  %18 = sext i32 %17 to i64
  %19 = getelementptr inbounds [16 x i64], ptr %16, i64 0, i64 %18
  %20 = load i64, ptr %19, align 8
  %21 = load i32, ptr %3, align 4
  %22 = sext i32 %21 to i64
  %23 = getelementptr inbounds [80 x i64], ptr %10, i64 0, i64 %22
  store i64 %20, ptr %23, align 8
  br label %24

24:                                               ; preds = %14
  %25 = load i32, ptr %3, align 4
  %26 = add nsw i32 %25, 1
  store i32 %26, ptr %3, align 4
  br label %11, !llvm.loop !9

27:                                               ; preds = %11
  store i32 16, ptr %3, align 4
  br label %28

28:                                               ; preds = %58, %27
  %29 = load i32, ptr %3, align 4
  %30 = icmp slt i32 %29, 80
  br i1 %30, label %31, label %61

31:                                               ; preds = %28
  %32 = load i32, ptr %3, align 4
  %33 = sub nsw i32 %32, 3
  %34 = sext i32 %33 to i64
  %35 = getelementptr inbounds [80 x i64], ptr %10, i64 0, i64 %34
  %36 = load i64, ptr %35, align 8
  %37 = load i32, ptr %3, align 4
  %38 = sub nsw i32 %37, 8
  %39 = sext i32 %38 to i64
  %40 = getelementptr inbounds [80 x i64], ptr %10, i64 0, i64 %39
  %41 = load i64, ptr %40, align 8
  %42 = xor i64 %36, %41
  %43 = load i32, ptr %3, align 4
  %44 = sub nsw i32 %43, 14
  %45 = sext i32 %44 to i64
  %46 = getelementptr inbounds [80 x i64], ptr %10, i64 0, i64 %45
  %47 = load i64, ptr %46, align 8
  %48 = xor i64 %42, %47
  %49 = load i32, ptr %3, align 4
  %50 = sub nsw i32 %49, 16
  %51 = sext i32 %50 to i64
  %52 = getelementptr inbounds [80 x i64], ptr %10, i64 0, i64 %51
  %53 = load i64, ptr %52, align 8
  %54 = xor i64 %48, %53
  %55 = load i32, ptr %3, align 4
  %56 = sext i32 %55 to i64
  %57 = getelementptr inbounds [80 x i64], ptr %10, i64 0, i64 %56
  store i64 %54, ptr %57, align 8
  br label %58

58:                                               ; preds = %31
  %59 = load i32, ptr %3, align 4
  %60 = add nsw i32 %59, 1
  store i32 %60, ptr %3, align 4
  br label %28, !llvm.loop !10

61:                                               ; preds = %28
  %62 = load ptr, ptr %2, align 8
  %63 = getelementptr inbounds %struct.SHA_INFO, ptr %62, i32 0, i32 0
  %64 = getelementptr inbounds [5 x i64], ptr %63, i64 0, i64 0
  %65 = load i64, ptr %64, align 8
  store i64 %65, ptr %5, align 8
  %66 = load ptr, ptr %2, align 8
  %67 = getelementptr inbounds %struct.SHA_INFO, ptr %66, i32 0, i32 0
  %68 = getelementptr inbounds [5 x i64], ptr %67, i64 0, i64 1
  %69 = load i64, ptr %68, align 8
  store i64 %69, ptr %6, align 8
  %70 = load ptr, ptr %2, align 8
  %71 = getelementptr inbounds %struct.SHA_INFO, ptr %70, i32 0, i32 0
  %72 = getelementptr inbounds [5 x i64], ptr %71, i64 0, i64 2
  %73 = load i64, ptr %72, align 8
  store i64 %73, ptr %7, align 8
  %74 = load ptr, ptr %2, align 8
  %75 = getelementptr inbounds %struct.SHA_INFO, ptr %74, i32 0, i32 0
  %76 = getelementptr inbounds [5 x i64], ptr %75, i64 0, i64 3
  %77 = load i64, ptr %76, align 8
  store i64 %77, ptr %8, align 8
  %78 = load ptr, ptr %2, align 8
  %79 = getelementptr inbounds %struct.SHA_INFO, ptr %78, i32 0, i32 0
  %80 = getelementptr inbounds [5 x i64], ptr %79, i64 0, i64 4
  %81 = load i64, ptr %80, align 8
  store i64 %81, ptr %9, align 8
  store i32 0, ptr %3, align 4
  br label %82

82:                                               ; preds = %117, %61
  %83 = load i32, ptr %3, align 4
  %84 = icmp slt i32 %83, 20
  br i1 %84, label %85, label %120

85:                                               ; preds = %82
  %86 = load i64, ptr %5, align 8
  %87 = shl i64 %86, 5
  %88 = load i64, ptr %5, align 8
  %89 = lshr i64 %88, 27
  %90 = or i64 %87, %89
  %91 = load i64, ptr %6, align 8
  %92 = load i64, ptr %7, align 8
  %93 = and i64 %91, %92
  %94 = load i64, ptr %6, align 8
  %95 = xor i64 %94, -1
  %96 = load i64, ptr %8, align 8
  %97 = and i64 %95, %96
  %98 = or i64 %93, %97
  %99 = add i64 %90, %98
  %100 = load i64, ptr %9, align 8
  %101 = add i64 %99, %100
  %102 = load i32, ptr %3, align 4
  %103 = sext i32 %102 to i64
  %104 = getelementptr inbounds [80 x i64], ptr %10, i64 0, i64 %103
  %105 = load i64, ptr %104, align 8
  %106 = add i64 %101, %105
  %107 = add i64 %106, 1518500249
  store i64 %107, ptr %4, align 8
  %108 = load i64, ptr %8, align 8
  store i64 %108, ptr %9, align 8
  %109 = load i64, ptr %7, align 8
  store i64 %109, ptr %8, align 8
  %110 = load i64, ptr %6, align 8
  %111 = shl i64 %110, 30
  %112 = load i64, ptr %6, align 8
  %113 = lshr i64 %112, 2
  %114 = or i64 %111, %113
  store i64 %114, ptr %7, align 8
  %115 = load i64, ptr %5, align 8
  store i64 %115, ptr %6, align 8
  %116 = load i64, ptr %4, align 8
  store i64 %116, ptr %5, align 8
  br label %117

117:                                              ; preds = %85
  %118 = load i32, ptr %3, align 4
  %119 = add nsw i32 %118, 1
  store i32 %119, ptr %3, align 4
  br label %82, !llvm.loop !11

120:                                              ; preds = %82
  store i32 20, ptr %3, align 4
  br label %121

121:                                              ; preds = %153, %120
  %122 = load i32, ptr %3, align 4
  %123 = icmp slt i32 %122, 40
  br i1 %123, label %124, label %156

124:                                              ; preds = %121
  %125 = load i64, ptr %5, align 8
  %126 = shl i64 %125, 5
  %127 = load i64, ptr %5, align 8
  %128 = lshr i64 %127, 27
  %129 = or i64 %126, %128
  %130 = load i64, ptr %6, align 8
  %131 = load i64, ptr %7, align 8
  %132 = xor i64 %130, %131
  %133 = load i64, ptr %8, align 8
  %134 = xor i64 %132, %133
  %135 = add i64 %129, %134
  %136 = load i64, ptr %9, align 8
  %137 = add i64 %135, %136
  %138 = load i32, ptr %3, align 4
  %139 = sext i32 %138 to i64
  %140 = getelementptr inbounds [80 x i64], ptr %10, i64 0, i64 %139
  %141 = load i64, ptr %140, align 8
  %142 = add i64 %137, %141
  %143 = add i64 %142, 1859775393
  store i64 %143, ptr %4, align 8
  %144 = load i64, ptr %8, align 8
  store i64 %144, ptr %9, align 8
  %145 = load i64, ptr %7, align 8
  store i64 %145, ptr %8, align 8
  %146 = load i64, ptr %6, align 8
  %147 = shl i64 %146, 30
  %148 = load i64, ptr %6, align 8
  %149 = lshr i64 %148, 2
  %150 = or i64 %147, %149
  store i64 %150, ptr %7, align 8
  %151 = load i64, ptr %5, align 8
  store i64 %151, ptr %6, align 8
  %152 = load i64, ptr %4, align 8
  store i64 %152, ptr %5, align 8
  br label %153

153:                                              ; preds = %124
  %154 = load i32, ptr %3, align 4
  %155 = add nsw i32 %154, 1
  store i32 %155, ptr %3, align 4
  br label %121, !llvm.loop !12

156:                                              ; preds = %121
  store i32 40, ptr %3, align 4
  br label %157

157:                                              ; preds = %195, %156
  %158 = load i32, ptr %3, align 4
  %159 = icmp slt i32 %158, 60
  br i1 %159, label %160, label %198

160:                                              ; preds = %157
  %161 = load i64, ptr %5, align 8
  %162 = shl i64 %161, 5
  %163 = load i64, ptr %5, align 8
  %164 = lshr i64 %163, 27
  %165 = or i64 %162, %164
  %166 = load i64, ptr %6, align 8
  %167 = load i64, ptr %7, align 8
  %168 = and i64 %166, %167
  %169 = load i64, ptr %6, align 8
  %170 = load i64, ptr %8, align 8
  %171 = and i64 %169, %170
  %172 = or i64 %168, %171
  %173 = load i64, ptr %7, align 8
  %174 = load i64, ptr %8, align 8
  %175 = and i64 %173, %174
  %176 = or i64 %172, %175
  %177 = add i64 %165, %176
  %178 = load i64, ptr %9, align 8
  %179 = add i64 %177, %178
  %180 = load i32, ptr %3, align 4
  %181 = sext i32 %180 to i64
  %182 = getelementptr inbounds [80 x i64], ptr %10, i64 0, i64 %181
  %183 = load i64, ptr %182, align 8
  %184 = add i64 %179, %183
  %185 = add i64 %184, 2400959708
  store i64 %185, ptr %4, align 8
  %186 = load i64, ptr %8, align 8
  store i64 %186, ptr %9, align 8
  %187 = load i64, ptr %7, align 8
  store i64 %187, ptr %8, align 8
  %188 = load i64, ptr %6, align 8
  %189 = shl i64 %188, 30
  %190 = load i64, ptr %6, align 8
  %191 = lshr i64 %190, 2
  %192 = or i64 %189, %191
  store i64 %192, ptr %7, align 8
  %193 = load i64, ptr %5, align 8
  store i64 %193, ptr %6, align 8
  %194 = load i64, ptr %4, align 8
  store i64 %194, ptr %5, align 8
  br label %195

195:                                              ; preds = %160
  %196 = load i32, ptr %3, align 4
  %197 = add nsw i32 %196, 1
  store i32 %197, ptr %3, align 4
  br label %157, !llvm.loop !13

198:                                              ; preds = %157
  store i32 60, ptr %3, align 4
  br label %199

199:                                              ; preds = %231, %198
  %200 = load i32, ptr %3, align 4
  %201 = icmp slt i32 %200, 80
  br i1 %201, label %202, label %234

202:                                              ; preds = %199
  %203 = load i64, ptr %5, align 8
  %204 = shl i64 %203, 5
  %205 = load i64, ptr %5, align 8
  %206 = lshr i64 %205, 27
  %207 = or i64 %204, %206
  %208 = load i64, ptr %6, align 8
  %209 = load i64, ptr %7, align 8
  %210 = xor i64 %208, %209
  %211 = load i64, ptr %8, align 8
  %212 = xor i64 %210, %211
  %213 = add i64 %207, %212
  %214 = load i64, ptr %9, align 8
  %215 = add i64 %213, %214
  %216 = load i32, ptr %3, align 4
  %217 = sext i32 %216 to i64
  %218 = getelementptr inbounds [80 x i64], ptr %10, i64 0, i64 %217
  %219 = load i64, ptr %218, align 8
  %220 = add i64 %215, %219
  %221 = add i64 %220, 3395469782
  store i64 %221, ptr %4, align 8
  %222 = load i64, ptr %8, align 8
  store i64 %222, ptr %9, align 8
  %223 = load i64, ptr %7, align 8
  store i64 %223, ptr %8, align 8
  %224 = load i64, ptr %6, align 8
  %225 = shl i64 %224, 30
  %226 = load i64, ptr %6, align 8
  %227 = lshr i64 %226, 2
  %228 = or i64 %225, %227
  store i64 %228, ptr %7, align 8
  %229 = load i64, ptr %5, align 8
  store i64 %229, ptr %6, align 8
  %230 = load i64, ptr %4, align 8
  store i64 %230, ptr %5, align 8
  br label %231

231:                                              ; preds = %202
  %232 = load i32, ptr %3, align 4
  %233 = add nsw i32 %232, 1
  store i32 %233, ptr %3, align 4
  br label %199, !llvm.loop !14

234:                                              ; preds = %199
  %235 = load i64, ptr %5, align 8
  %236 = load ptr, ptr %2, align 8
  %237 = getelementptr inbounds %struct.SHA_INFO, ptr %236, i32 0, i32 0
  %238 = getelementptr inbounds [5 x i64], ptr %237, i64 0, i64 0
  %239 = load i64, ptr %238, align 8
  %240 = add i64 %239, %235
  store i64 %240, ptr %238, align 8
  %241 = load i64, ptr %6, align 8
  %242 = load ptr, ptr %2, align 8
  %243 = getelementptr inbounds %struct.SHA_INFO, ptr %242, i32 0, i32 0
  %244 = getelementptr inbounds [5 x i64], ptr %243, i64 0, i64 1
  %245 = load i64, ptr %244, align 8
  %246 = add i64 %245, %241
  store i64 %246, ptr %244, align 8
  %247 = load i64, ptr %7, align 8
  %248 = load ptr, ptr %2, align 8
  %249 = getelementptr inbounds %struct.SHA_INFO, ptr %248, i32 0, i32 0
  %250 = getelementptr inbounds [5 x i64], ptr %249, i64 0, i64 2
  %251 = load i64, ptr %250, align 8
  %252 = add i64 %251, %247
  store i64 %252, ptr %250, align 8
  %253 = load i64, ptr %8, align 8
  %254 = load ptr, ptr %2, align 8
  %255 = getelementptr inbounds %struct.SHA_INFO, ptr %254, i32 0, i32 0
  %256 = getelementptr inbounds [5 x i64], ptr %255, i64 0, i64 3
  %257 = load i64, ptr %256, align 8
  %258 = add i64 %257, %253
  store i64 %258, ptr %256, align 8
  %259 = load i64, ptr %9, align 8
  %260 = load ptr, ptr %2, align 8
  %261 = getelementptr inbounds %struct.SHA_INFO, ptr %260, i32 0, i32 0
  %262 = getelementptr inbounds [5 x i64], ptr %261, i64 0, i64 4
  %263 = load i64, ptr %262, align 8
  %264 = add i64 %263, %259
  store i64 %264, ptr %262, align 8
  ret void
}

; Function Attrs: noinline nounwind optnone ssp uwtable(sync)
define void @sha_final(ptr noundef %0) #0 {
  %2 = alloca ptr, align 8
  %3 = alloca i32, align 4
  %4 = alloca i64, align 8
  %5 = alloca i64, align 8
  store ptr %0, ptr %2, align 8
  %6 = load ptr, ptr %2, align 8
  %7 = getelementptr inbounds %struct.SHA_INFO, ptr %6, i32 0, i32 1
  %8 = load i64, ptr %7, align 8
  store i64 %8, ptr %4, align 8
  %9 = load ptr, ptr %2, align 8
  %10 = getelementptr inbounds %struct.SHA_INFO, ptr %9, i32 0, i32 2
  %11 = load i64, ptr %10, align 8
  store i64 %11, ptr %5, align 8
  %12 = load i64, ptr %4, align 8
  %13 = lshr i64 %12, 3
  %14 = and i64 %13, 63
  %15 = trunc i64 %14 to i32
  store i32 %15, ptr %3, align 4
  %16 = load ptr, ptr %2, align 8
  %17 = getelementptr inbounds %struct.SHA_INFO, ptr %16, i32 0, i32 3
  %18 = getelementptr inbounds [16 x i64], ptr %17, i64 0, i64 0
  %19 = load i32, ptr %3, align 4
  %20 = add nsw i32 %19, 1
  store i32 %20, ptr %3, align 4
  %21 = sext i32 %19 to i64
  %22 = getelementptr inbounds i8, ptr %18, i64 %21
  store i8 -128, ptr %22, align 1
  %23 = load i32, ptr %3, align 4
  %24 = icmp sgt i32 %23, 56
  br i1 %24, label %25, label %51

25:                                               ; preds = %1
  %26 = load ptr, ptr %2, align 8
  %27 = getelementptr inbounds %struct.SHA_INFO, ptr %26, i32 0, i32 3
  %28 = load i32, ptr %3, align 4
  %29 = sext i32 %28 to i64
  %30 = getelementptr inbounds i8, ptr %27, i64 %29
  %31 = load i32, ptr %3, align 4
  %32 = sub nsw i32 64, %31
  %33 = sext i32 %32 to i64
  %34 = load ptr, ptr %2, align 8
  %35 = getelementptr inbounds %struct.SHA_INFO, ptr %34, i32 0, i32 3
  %36 = load i32, ptr %3, align 4
  %37 = sext i32 %36 to i64
  %38 = getelementptr inbounds i8, ptr %35, i64 %37
  %39 = call i64 @llvm.objectsize.i64.p0(ptr %38, i1 false, i1 true, i1 false)
  %40 = call ptr @__memset_chk(ptr noundef %30, i32 noundef 0, i64 noundef %33, i64 noundef %39) #4
  %41 = load ptr, ptr %2, align 8
  %42 = getelementptr inbounds %struct.SHA_INFO, ptr %41, i32 0, i32 3
  %43 = getelementptr inbounds [16 x i64], ptr %42, i64 0, i64 0
  call void @byte_reverse(ptr noundef %43, i32 noundef 64)
  %44 = load ptr, ptr %2, align 8
  call void @sha_transform(ptr noundef %44)
  %45 = load ptr, ptr %2, align 8
  %46 = getelementptr inbounds %struct.SHA_INFO, ptr %45, i32 0, i32 3
  %47 = load ptr, ptr %2, align 8
  %48 = getelementptr inbounds %struct.SHA_INFO, ptr %47, i32 0, i32 3
  %49 = call i64 @llvm.objectsize.i64.p0(ptr %48, i1 false, i1 true, i1 false)
  %50 = call ptr @__memset_chk(ptr noundef %46, i32 noundef 0, i64 noundef 56, i64 noundef %49) #4
  br label %67

51:                                               ; preds = %1
  %52 = load ptr, ptr %2, align 8
  %53 = getelementptr inbounds %struct.SHA_INFO, ptr %52, i32 0, i32 3
  %54 = load i32, ptr %3, align 4
  %55 = sext i32 %54 to i64
  %56 = getelementptr inbounds i8, ptr %53, i64 %55
  %57 = load i32, ptr %3, align 4
  %58 = sub nsw i32 56, %57
  %59 = sext i32 %58 to i64
  %60 = load ptr, ptr %2, align 8
  %61 = getelementptr inbounds %struct.SHA_INFO, ptr %60, i32 0, i32 3
  %62 = load i32, ptr %3, align 4
  %63 = sext i32 %62 to i64
  %64 = getelementptr inbounds i8, ptr %61, i64 %63
  %65 = call i64 @llvm.objectsize.i64.p0(ptr %64, i1 false, i1 true, i1 false)
  %66 = call ptr @__memset_chk(ptr noundef %56, i32 noundef 0, i64 noundef %59, i64 noundef %65) #4
  br label %67

67:                                               ; preds = %51, %25
  %68 = load ptr, ptr %2, align 8
  %69 = getelementptr inbounds %struct.SHA_INFO, ptr %68, i32 0, i32 3
  %70 = getelementptr inbounds [16 x i64], ptr %69, i64 0, i64 0
  call void @byte_reverse(ptr noundef %70, i32 noundef 64)
  %71 = load i64, ptr %5, align 8
  %72 = load ptr, ptr %2, align 8
  %73 = getelementptr inbounds %struct.SHA_INFO, ptr %72, i32 0, i32 3
  %74 = getelementptr inbounds [16 x i64], ptr %73, i64 0, i64 14
  store i64 %71, ptr %74, align 8
  %75 = load i64, ptr %4, align 8
  %76 = load ptr, ptr %2, align 8
  %77 = getelementptr inbounds %struct.SHA_INFO, ptr %76, i32 0, i32 3
  %78 = getelementptr inbounds [16 x i64], ptr %77, i64 0, i64 15
  store i64 %75, ptr %78, align 8
  %79 = load ptr, ptr %2, align 8
  call void @sha_transform(ptr noundef %79)
  ret void
}

; Function Attrs: nounwind
declare ptr @__memset_chk(ptr noundef, i32 noundef, i64 noundef, i64 noundef) #1

; Function Attrs: noinline nounwind optnone ssp uwtable(sync)
define void @sha_stream(ptr noundef %0, ptr noundef %1) #0 {
  %3 = alloca ptr, align 8
  %4 = alloca ptr, align 8
  %5 = alloca i32, align 4
  %6 = alloca [8192 x i8], align 1
  store ptr %0, ptr %3, align 8
  store ptr %1, ptr %4, align 8
  %7 = load ptr, ptr %3, align 8
  call void @sha_init(ptr noundef %7)
  br label %8

8:                                                ; preds = %14, %2
  %9 = getelementptr inbounds [8192 x i8], ptr %6, i64 0, i64 0
  %10 = load ptr, ptr %4, align 8
  %11 = call i64 @fread(ptr noundef %9, i64 noundef 1, i64 noundef 8192, ptr noundef %10)
  %12 = trunc i64 %11 to i32
  store i32 %12, ptr %5, align 4
  %13 = icmp sgt i32 %12, 0
  br i1 %13, label %14, label %18

14:                                               ; preds = %8
  %15 = load ptr, ptr %3, align 8
  %16 = getelementptr inbounds [8192 x i8], ptr %6, i64 0, i64 0
  %17 = load i32, ptr %5, align 4
  call void @sha_update(ptr noundef %15, ptr noundef %16, i32 noundef %17)
  br label %8, !llvm.loop !15

18:                                               ; preds = %8
  %19 = load ptr, ptr %3, align 8
  call void @sha_final(ptr noundef %19)
  ret void
}

declare i64 @fread(ptr noundef, i64 noundef, i64 noundef, ptr noundef) #3

; Function Attrs: noinline nounwind optnone ssp uwtable(sync)
define void @sha_print(ptr noundef %0) #0 {
  %2 = alloca ptr, align 8
  store ptr %0, ptr %2, align 8
  %3 = load ptr, ptr %2, align 8
  %4 = getelementptr inbounds %struct.SHA_INFO, ptr %3, i32 0, i32 0
  %5 = getelementptr inbounds [5 x i64], ptr %4, i64 0, i64 0
  %6 = load i64, ptr %5, align 8
  %7 = load ptr, ptr %2, align 8
  %8 = getelementptr inbounds %struct.SHA_INFO, ptr %7, i32 0, i32 0
  %9 = getelementptr inbounds [5 x i64], ptr %8, i64 0, i64 1
  %10 = load i64, ptr %9, align 8
  %11 = load ptr, ptr %2, align 8
  %12 = getelementptr inbounds %struct.SHA_INFO, ptr %11, i32 0, i32 0
  %13 = getelementptr inbounds [5 x i64], ptr %12, i64 0, i64 2
  %14 = load i64, ptr %13, align 8
  %15 = load ptr, ptr %2, align 8
  %16 = getelementptr inbounds %struct.SHA_INFO, ptr %15, i32 0, i32 0
  %17 = getelementptr inbounds [5 x i64], ptr %16, i64 0, i64 3
  %18 = load i64, ptr %17, align 8
  %19 = load ptr, ptr %2, align 8
  %20 = getelementptr inbounds %struct.SHA_INFO, ptr %19, i32 0, i32 0
  %21 = getelementptr inbounds [5 x i64], ptr %20, i64 0, i64 4
  %22 = load i64, ptr %21, align 8
  %23 = call i32 (ptr, ...) @printf(ptr noundef @.str, i64 noundef %6, i64 noundef %10, i64 noundef %14, i64 noundef %18, i64 noundef %22)
  ret void
}

declare i32 @printf(ptr noundef, ...) #3

; Function Attrs: noinline nounwind optnone ssp uwtable(sync)
define i32 @main(i32 noundef %0, ptr noundef %1) #0 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca ptr, align 8
  %7 = alloca %struct.SHA_INFO, align 8
  store i32 0, ptr %3, align 4
  store i32 %0, ptr %4, align 4
  store ptr %1, ptr %5, align 8
  %8 = load i32, ptr %4, align 4
  %9 = icmp slt i32 %8, 2
  br i1 %9, label %10, label %13

10:                                               ; preds = %2
  %11 = load ptr, ptr @__stdinp, align 8
  store ptr %11, ptr %6, align 8
  %12 = load ptr, ptr %6, align 8
  call void @sha_stream(ptr noundef %7, ptr noundef %12)
  call void @sha_print(ptr noundef %7)
  br label %35

13:                                               ; preds = %2
  br label %14

14:                                               ; preds = %33, %13
  %15 = load i32, ptr %4, align 4
  %16 = add nsw i32 %15, -1
  store i32 %16, ptr %4, align 4
  %17 = icmp ne i32 %16, 0
  br i1 %17, label %18, label %34

18:                                               ; preds = %14
  %19 = load ptr, ptr %5, align 8
  %20 = getelementptr inbounds ptr, ptr %19, i32 1
  store ptr %20, ptr %5, align 8
  %21 = load ptr, ptr %20, align 8
  %22 = call ptr @"\01_fopen"(ptr noundef %21, ptr noundef @.str.1)
  store ptr %22, ptr %6, align 8
  %23 = load ptr, ptr %6, align 8
  %24 = icmp eq ptr %23, null
  br i1 %24, label %25, label %29

25:                                               ; preds = %18
  %26 = load ptr, ptr %5, align 8
  %27 = load ptr, ptr %26, align 8
  %28 = call i32 (ptr, ...) @printf(ptr noundef @.str.2, ptr noundef %27)
  br label %33

29:                                               ; preds = %18
  %30 = load ptr, ptr %6, align 8
  call void @sha_stream(ptr noundef %7, ptr noundef %30)
  call void @sha_print(ptr noundef %7)
  %31 = load ptr, ptr %6, align 8
  %32 = call i32 @fclose(ptr noundef %31)
  br label %33

33:                                               ; preds = %29, %25
  br label %14, !llvm.loop !16

34:                                               ; preds = %14
  br label %35

35:                                               ; preds = %34, %10
  ret i32 0
}

declare ptr @"\01_fopen"(ptr noundef, ptr noundef) #3

declare i32 @fclose(ptr noundef) #3

attributes #0 = { noinline nounwind optnone ssp uwtable(sync) "frame-pointer"="non-leaf" "no-trapping-math"="true" "probe-stack"="__chkstk_darwin" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+aes,+crc,+dotprod,+fp-armv8,+fp16fml,+fullfp16,+lse,+neon,+ras,+rcpc,+rdm,+sha2,+sha3,+v8.1a,+v8.2a,+v8.3a,+v8.4a,+v8.5a,+v8a,+zcm,+zcz" }
attributes #1 = { nounwind "frame-pointer"="non-leaf" "no-trapping-math"="true" "probe-stack"="__chkstk_darwin" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+aes,+crc,+dotprod,+fp-armv8,+fp16fml,+fullfp16,+lse,+neon,+ras,+rcpc,+rdm,+sha2,+sha3,+v8.1a,+v8.2a,+v8.3a,+v8.4a,+v8.5a,+v8a,+zcm,+zcz" }
attributes #2 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }
attributes #3 = { "frame-pointer"="non-leaf" "no-trapping-math"="true" "probe-stack"="__chkstk_darwin" "stack-protector-buffer-size"="8" "target-cpu"="x86-64" "target-features"="+aes,+crc,+dotprod,+fp-armv8,+fp16fml,+fullfp16,+lse,+neon,+ras,+rcpc,+rdm,+sha2,+sha3,+v8.1a,+v8.2a,+v8.3a,+v8.4a,+v8.5a,+v8a,+zcm,+zcz" }
attributes #4 = { nounwind }

!llvm.module.flags = !{!0, !1, !2, !3, !4}
!llvm.ident = !{!5}

!0 = !{i32 2, !"SDK Version", [2 x i32] [i32 15, i32 2]}
!1 = !{i32 1, !"wchar_size", i32 4}
!2 = !{i32 8, !"PIC Level", i32 2}
!3 = !{i32 7, !"uwtable", i32 1}
!4 = !{i32 7, !"frame-pointer", i32 1}
!5 = !{!"Apple clang version 16.0.0 (clang-1600.0.26.6)"}
!6 = distinct !{!6, !7}
!7 = !{!"llvm.loop.mustprogress"}
!8 = distinct !{!8, !7}
!9 = distinct !{!9, !7}
!10 = distinct !{!10, !7}
!11 = distinct !{!11, !7}
!12 = distinct !{!12, !7}
!13 = distinct !{!13, !7}
!14 = distinct !{!14, !7}
!15 = distinct !{!15, !7}
!16 = distinct !{!16, !7}
