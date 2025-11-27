; ModuleID = 'dijkstra.c'
source_filename = "dijkstra.c"
target datalayout = "e-m:o-i64:64-i128:128-n32:64-S128"
target triple = "arm64-apple-macosx14.0.0"

%struct._NODE = type { i32, i32 }
%struct._QITEM = type { i32, i32, i32, ptr }

@qHead = global ptr null, align 8
@g_qCount = global i32 0, align 4
@.str = private unnamed_addr constant [4 x i8] c" %d\00", align 1
@__stdoutp = external global ptr, align 8
@__stderrp = external global ptr, align 8
@.str.1 = private unnamed_addr constant [16 x i8] c"Out of memory.\0A\00", align 1
@ch = common global i32 0, align 4
@rgnNodes = common global [100 x %struct._NODE] zeroinitializer, align 4
@.str.2 = private unnamed_addr constant [54 x i8] c"Shortest path is 0 in cost. Just stay where you are.\0A\00", align 1
@iNode = common global i32 0, align 4
@iDist = common global i32 0, align 4
@iPrev = common global i32 0, align 4
@i = common global i32 0, align 4
@AdjMatrix = common global [100 x [100 x i32]] zeroinitializer, align 4
@iCost = common global i32 0, align 4
@.str.3 = private unnamed_addr constant [30 x i8] c"Shortest path is %d in cost. \00", align 1
@.str.4 = private unnamed_addr constant [10 x i8] c"Path is: \00", align 1
@.str.5 = private unnamed_addr constant [2 x i8] c"\0A\00", align 1
@.str.6 = private unnamed_addr constant [28 x i8] c"Usage: dijkstra <filename>\0A\00", align 1
@.str.7 = private unnamed_addr constant [41 x i8] c"Only supports matrix size is #define'd.\0A\00", align 1
@.str.8 = private unnamed_addr constant [2 x i8] c"r\00", align 1
@.str.9 = private unnamed_addr constant [3 x i8] c"%d\00", align 1

; Function Attrs: noinline nounwind optnone ssp uwtable(sync)
define void @print_path(ptr noundef %0, i32 noundef %1) #0 {
  %3 = alloca ptr, align 8
  %4 = alloca i32, align 4
  store ptr %0, ptr %3, align 8
  store i32 %1, ptr %4, align 4
  %5 = load ptr, ptr %3, align 8
  %6 = load i32, ptr %4, align 4
  %7 = sext i32 %6 to i64
  %8 = getelementptr inbounds %struct._NODE, ptr %5, i64 %7
  %9 = getelementptr inbounds %struct._NODE, ptr %8, i32 0, i32 1
  %10 = load i32, ptr %9, align 4
  %11 = icmp ne i32 %10, 9999
  br i1 %11, label %12, label %20

12:                                               ; preds = %2
  %13 = load ptr, ptr %3, align 8
  %14 = load ptr, ptr %3, align 8
  %15 = load i32, ptr %4, align 4
  %16 = sext i32 %15 to i64
  %17 = getelementptr inbounds %struct._NODE, ptr %14, i64 %16
  %18 = getelementptr inbounds %struct._NODE, ptr %17, i32 0, i32 1
  %19 = load i32, ptr %18, align 4
  call void @print_path(ptr noundef %13, i32 noundef %19)
  br label %20

20:                                               ; preds = %12, %2
  %21 = load i32, ptr %4, align 4
  %22 = call i32 (ptr, ...) @printf(ptr noundef @.str, i32 noundef %21)
  %23 = load ptr, ptr @__stdoutp, align 8
  %24 = call i32 @fflush(ptr noundef %23)
  ret void
}

declare i32 @printf(ptr noundef, ...) #1

declare i32 @fflush(ptr noundef) #1

; Function Attrs: noinline nounwind optnone ssp uwtable(sync)
define void @enqueue(i32 noundef %0, i32 noundef %1, i32 noundef %2) #0 {
  %4 = alloca i32, align 4
  %5 = alloca i32, align 4
  %6 = alloca i32, align 4
  %7 = alloca ptr, align 8
  %8 = alloca ptr, align 8
  store i32 %0, ptr %4, align 4
  store i32 %1, ptr %5, align 4
  store i32 %2, ptr %6, align 4
  %9 = call ptr @malloc(i64 noundef 24) #4
  store ptr %9, ptr %7, align 8
  %10 = load ptr, ptr @qHead, align 8
  store ptr %10, ptr %8, align 8
  %11 = load ptr, ptr %7, align 8
  %12 = icmp ne ptr %11, null
  br i1 %12, label %16, label %13

13:                                               ; preds = %3
  %14 = load ptr, ptr @__stderrp, align 8
  %15 = call i32 (ptr, ptr, ...) @fprintf(ptr noundef %14, ptr noundef @.str.1)
  call void @exit(i32 noundef 1) #5
  unreachable

16:                                               ; preds = %3
  %17 = load i32, ptr %4, align 4
  %18 = load ptr, ptr %7, align 8
  %19 = getelementptr inbounds %struct._QITEM, ptr %18, i32 0, i32 0
  store i32 %17, ptr %19, align 8
  %20 = load i32, ptr %5, align 4
  %21 = load ptr, ptr %7, align 8
  %22 = getelementptr inbounds %struct._QITEM, ptr %21, i32 0, i32 1
  store i32 %20, ptr %22, align 4
  %23 = load i32, ptr %6, align 4
  %24 = load ptr, ptr %7, align 8
  %25 = getelementptr inbounds %struct._QITEM, ptr %24, i32 0, i32 2
  store i32 %23, ptr %25, align 8
  %26 = load ptr, ptr %7, align 8
  %27 = getelementptr inbounds %struct._QITEM, ptr %26, i32 0, i32 3
  store ptr null, ptr %27, align 8
  %28 = load ptr, ptr %8, align 8
  %29 = icmp ne ptr %28, null
  br i1 %29, label %32, label %30

30:                                               ; preds = %16
  %31 = load ptr, ptr %7, align 8
  store ptr %31, ptr @qHead, align 8
  br label %46

32:                                               ; preds = %16
  br label %33

33:                                               ; preds = %38, %32
  %34 = load ptr, ptr %8, align 8
  %35 = getelementptr inbounds %struct._QITEM, ptr %34, i32 0, i32 3
  %36 = load ptr, ptr %35, align 8
  %37 = icmp ne ptr %36, null
  br i1 %37, label %38, label %42

38:                                               ; preds = %33
  %39 = load ptr, ptr %8, align 8
  %40 = getelementptr inbounds %struct._QITEM, ptr %39, i32 0, i32 3
  %41 = load ptr, ptr %40, align 8
  store ptr %41, ptr %8, align 8
  br label %33, !llvm.loop !6

42:                                               ; preds = %33
  %43 = load ptr, ptr %7, align 8
  %44 = load ptr, ptr %8, align 8
  %45 = getelementptr inbounds %struct._QITEM, ptr %44, i32 0, i32 3
  store ptr %43, ptr %45, align 8
  br label %46

46:                                               ; preds = %42, %30
  %47 = load i32, ptr @g_qCount, align 4
  %48 = add nsw i32 %47, 1
  store i32 %48, ptr @g_qCount, align 4
  ret void
}

; Function Attrs: allocsize(0)
declare ptr @malloc(i64 noundef) #2

declare i32 @fprintf(ptr noundef, ptr noundef, ...) #1

; Function Attrs: noreturn
declare void @exit(i32 noundef) #3

; Function Attrs: noinline nounwind optnone ssp uwtable(sync)
define void @dequeue(ptr noundef %0, ptr noundef %1, ptr noundef %2) #0 {
  %4 = alloca ptr, align 8
  %5 = alloca ptr, align 8
  %6 = alloca ptr, align 8
  %7 = alloca ptr, align 8
  store ptr %0, ptr %4, align 8
  store ptr %1, ptr %5, align 8
  store ptr %2, ptr %6, align 8
  %8 = load ptr, ptr @qHead, align 8
  store ptr %8, ptr %7, align 8
  %9 = load ptr, ptr @qHead, align 8
  %10 = icmp ne ptr %9, null
  br i1 %10, label %11, label %30

11:                                               ; preds = %3
  %12 = load ptr, ptr @qHead, align 8
  %13 = getelementptr inbounds %struct._QITEM, ptr %12, i32 0, i32 0
  %14 = load i32, ptr %13, align 8
  %15 = load ptr, ptr %4, align 8
  store i32 %14, ptr %15, align 4
  %16 = load ptr, ptr @qHead, align 8
  %17 = getelementptr inbounds %struct._QITEM, ptr %16, i32 0, i32 1
  %18 = load i32, ptr %17, align 4
  %19 = load ptr, ptr %5, align 8
  store i32 %18, ptr %19, align 4
  %20 = load ptr, ptr @qHead, align 8
  %21 = getelementptr inbounds %struct._QITEM, ptr %20, i32 0, i32 2
  %22 = load i32, ptr %21, align 8
  %23 = load ptr, ptr %6, align 8
  store i32 %22, ptr %23, align 4
  %24 = load ptr, ptr @qHead, align 8
  %25 = getelementptr inbounds %struct._QITEM, ptr %24, i32 0, i32 3
  %26 = load ptr, ptr %25, align 8
  store ptr %26, ptr @qHead, align 8
  %27 = load ptr, ptr %7, align 8
  call void @free(ptr noundef %27)
  %28 = load i32, ptr @g_qCount, align 4
  %29 = add nsw i32 %28, -1
  store i32 %29, ptr @g_qCount, align 4
  br label %30

30:                                               ; preds = %11, %3
  ret void
}

declare void @free(ptr noundef) #1

; Function Attrs: noinline nounwind optnone ssp uwtable(sync)
define i32 @qcount() #0 {
  %1 = load i32, ptr @g_qCount, align 4
  ret i32 %1
}

; Function Attrs: noinline nounwind optnone ssp uwtable(sync)
define i32 @dijkstra(i32 noundef %0, i32 noundef %1) #0 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca i32, align 4
  store i32 %0, ptr %4, align 4
  store i32 %1, ptr %5, align 4
  store i32 0, ptr @ch, align 4
  br label %6

6:                                                ; preds = %18, %2
  %7 = load i32, ptr @ch, align 4
  %8 = icmp slt i32 %7, 100
  br i1 %8, label %9, label %21

9:                                                ; preds = %6
  %10 = load i32, ptr @ch, align 4
  %11 = sext i32 %10 to i64
  %12 = getelementptr inbounds [100 x %struct._NODE], ptr @rgnNodes, i64 0, i64 %11
  %13 = getelementptr inbounds %struct._NODE, ptr %12, i32 0, i32 0
  store i32 9999, ptr %13, align 4
  %14 = load i32, ptr @ch, align 4
  %15 = sext i32 %14 to i64
  %16 = getelementptr inbounds [100 x %struct._NODE], ptr @rgnNodes, i64 0, i64 %15
  %17 = getelementptr inbounds %struct._NODE, ptr %16, i32 0, i32 1
  store i32 9999, ptr %17, align 4
  br label %18

18:                                               ; preds = %9
  %19 = load i32, ptr @ch, align 4
  %20 = add nsw i32 %19, 1
  store i32 %20, ptr @ch, align 4
  br label %6, !llvm.loop !8

21:                                               ; preds = %6
  %22 = load i32, ptr %4, align 4
  %23 = load i32, ptr %5, align 4
  %24 = icmp eq i32 %22, %23
  br i1 %24, label %25, label %27

25:                                               ; preds = %21
  %26 = call i32 (ptr, ...) @printf(ptr noundef @.str.2)
  br label %104

27:                                               ; preds = %21
  %28 = load i32, ptr %4, align 4
  %29 = sext i32 %28 to i64
  %30 = getelementptr inbounds [100 x %struct._NODE], ptr @rgnNodes, i64 0, i64 %29
  %31 = getelementptr inbounds %struct._NODE, ptr %30, i32 0, i32 0
  store i32 0, ptr %31, align 4
  %32 = load i32, ptr %4, align 4
  %33 = sext i32 %32 to i64
  %34 = getelementptr inbounds [100 x %struct._NODE], ptr @rgnNodes, i64 0, i64 %33
  %35 = getelementptr inbounds %struct._NODE, ptr %34, i32 0, i32 1
  store i32 9999, ptr %35, align 4
  %36 = load i32, ptr %4, align 4
  call void @enqueue(i32 noundef %36, i32 noundef 0, i32 noundef 9999)
  br label %37

37:                                               ; preds = %93, %27
  %38 = call i32 @qcount()
  %39 = icmp sgt i32 %38, 0
  br i1 %39, label %40, label %94

40:                                               ; preds = %37
  call void @dequeue(ptr noundef @iNode, ptr noundef @iDist, ptr noundef @iPrev)
  store i32 0, ptr @i, align 4
  br label %41

41:                                               ; preds = %90, %40
  %42 = load i32, ptr @i, align 4
  %43 = icmp slt i32 %42, 100
  br i1 %43, label %44, label %93

44:                                               ; preds = %41
  %45 = load i32, ptr @iNode, align 4
  %46 = sext i32 %45 to i64
  %47 = getelementptr inbounds [100 x [100 x i32]], ptr @AdjMatrix, i64 0, i64 %46
  %48 = load i32, ptr @i, align 4
  %49 = sext i32 %48 to i64
  %50 = getelementptr inbounds [100 x i32], ptr %47, i64 0, i64 %49
  %51 = load i32, ptr %50, align 4
  store i32 %51, ptr @iCost, align 4
  %52 = icmp ne i32 %51, 9999
  br i1 %52, label %53, label %89

53:                                               ; preds = %44
  %54 = load i32, ptr @i, align 4
  %55 = sext i32 %54 to i64
  %56 = getelementptr inbounds [100 x %struct._NODE], ptr @rgnNodes, i64 0, i64 %55
  %57 = getelementptr inbounds %struct._NODE, ptr %56, i32 0, i32 0
  %58 = load i32, ptr %57, align 4
  %59 = icmp eq i32 9999, %58
  br i1 %59, label %70, label %60

60:                                               ; preds = %53
  %61 = load i32, ptr @i, align 4
  %62 = sext i32 %61 to i64
  %63 = getelementptr inbounds [100 x %struct._NODE], ptr @rgnNodes, i64 0, i64 %62
  %64 = getelementptr inbounds %struct._NODE, ptr %63, i32 0, i32 0
  %65 = load i32, ptr %64, align 4
  %66 = load i32, ptr @iCost, align 4
  %67 = load i32, ptr @iDist, align 4
  %68 = add nsw i32 %66, %67
  %69 = icmp sgt i32 %65, %68
  br i1 %69, label %70, label %88

70:                                               ; preds = %60, %53
  %71 = load i32, ptr @iDist, align 4
  %72 = load i32, ptr @iCost, align 4
  %73 = add nsw i32 %71, %72
  %74 = load i32, ptr @i, align 4
  %75 = sext i32 %74 to i64
  %76 = getelementptr inbounds [100 x %struct._NODE], ptr @rgnNodes, i64 0, i64 %75
  %77 = getelementptr inbounds %struct._NODE, ptr %76, i32 0, i32 0
  store i32 %73, ptr %77, align 4
  %78 = load i32, ptr @iNode, align 4
  %79 = load i32, ptr @i, align 4
  %80 = sext i32 %79 to i64
  %81 = getelementptr inbounds [100 x %struct._NODE], ptr @rgnNodes, i64 0, i64 %80
  %82 = getelementptr inbounds %struct._NODE, ptr %81, i32 0, i32 1
  store i32 %78, ptr %82, align 4
  %83 = load i32, ptr @i, align 4
  %84 = load i32, ptr @iDist, align 4
  %85 = load i32, ptr @iCost, align 4
  %86 = add nsw i32 %84, %85
  %87 = load i32, ptr @iNode, align 4
  call void @enqueue(i32 noundef %83, i32 noundef %86, i32 noundef %87)
  br label %88

88:                                               ; preds = %70, %60
  br label %89

89:                                               ; preds = %88, %44
  br label %90

90:                                               ; preds = %89
  %91 = load i32, ptr @i, align 4
  %92 = add nsw i32 %91, 1
  store i32 %92, ptr @i, align 4
  br label %41, !llvm.loop !9

93:                                               ; preds = %41
  br label %37, !llvm.loop !10

94:                                               ; preds = %37
  %95 = load i32, ptr %5, align 4
  %96 = sext i32 %95 to i64
  %97 = getelementptr inbounds [100 x %struct._NODE], ptr @rgnNodes, i64 0, i64 %96
  %98 = getelementptr inbounds %struct._NODE, ptr %97, i32 0, i32 0
  %99 = load i32, ptr %98, align 4
  %100 = call i32 (ptr, ...) @printf(ptr noundef @.str.3, i32 noundef %99)
  %101 = call i32 (ptr, ...) @printf(ptr noundef @.str.4)
  %102 = load i32, ptr %5, align 4
  call void @print_path(ptr noundef @rgnNodes, i32 noundef %102)
  %103 = call i32 (ptr, ...) @printf(ptr noundef @.str.5)
  br label %104

104:                                              ; preds = %94, %25
  %105 = load i32, ptr %3, align 4
  ret i32 %105
}

; Function Attrs: noinline nounwind optnone ssp uwtable(sync)
define i32 @main(i32 noundef %0, ptr noundef %1) #0 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca i32, align 4
  %7 = alloca i32, align 4
  %8 = alloca i32, align 4
  %9 = alloca ptr, align 8
  store i32 0, ptr %3, align 4
  store i32 %0, ptr %4, align 4
  store ptr %1, ptr %5, align 8
  %10 = load i32, ptr %4, align 4
  %11 = icmp slt i32 %10, 2
  br i1 %11, label %12, label %17

12:                                               ; preds = %2
  %13 = load ptr, ptr @__stderrp, align 8
  %14 = call i32 (ptr, ptr, ...) @fprintf(ptr noundef %13, ptr noundef @.str.6)
  %15 = load ptr, ptr @__stderrp, align 8
  %16 = call i32 (ptr, ptr, ...) @fprintf(ptr noundef %15, ptr noundef @.str.7)
  br label %17

17:                                               ; preds = %12, %2
  %18 = load ptr, ptr %5, align 8
  %19 = getelementptr inbounds ptr, ptr %18, i64 1
  %20 = load ptr, ptr %19, align 8
  %21 = call ptr @"\01_fopen"(ptr noundef %20, ptr noundef @.str.8)
  store ptr %21, ptr %9, align 8
  store i32 0, ptr %6, align 4
  br label %22

22:                                               ; preds = %43, %17
  %23 = load i32, ptr %6, align 4
  %24 = icmp slt i32 %23, 100
  br i1 %24, label %25, label %46

25:                                               ; preds = %22
  store i32 0, ptr %7, align 4
  br label %26

26:                                               ; preds = %39, %25
  %27 = load i32, ptr %7, align 4
  %28 = icmp slt i32 %27, 100
  br i1 %28, label %29, label %42

29:                                               ; preds = %26
  %30 = load ptr, ptr %9, align 8
  %31 = call i32 (ptr, ptr, ...) @fscanf(ptr noundef %30, ptr noundef @.str.9, ptr noundef %8)
  %32 = load i32, ptr %8, align 4
  %33 = load i32, ptr %6, align 4
  %34 = sext i32 %33 to i64
  %35 = getelementptr inbounds [100 x [100 x i32]], ptr @AdjMatrix, i64 0, i64 %34
  %36 = load i32, ptr %7, align 4
  %37 = sext i32 %36 to i64
  %38 = getelementptr inbounds [100 x i32], ptr %35, i64 0, i64 %37
  store i32 %32, ptr %38, align 4
  br label %39

39:                                               ; preds = %29
  %40 = load i32, ptr %7, align 4
  %41 = add nsw i32 %40, 1
  store i32 %41, ptr %7, align 4
  br label %26, !llvm.loop !11

42:                                               ; preds = %26
  br label %43

43:                                               ; preds = %42
  %44 = load i32, ptr %6, align 4
  %45 = add nsw i32 %44, 1
  store i32 %45, ptr %6, align 4
  br label %22, !llvm.loop !12

46:                                               ; preds = %22
  store i32 0, ptr %6, align 4
  store i32 50, ptr %7, align 4
  br label %47

47:                                               ; preds = %56, %46
  %48 = load i32, ptr %6, align 4
  %49 = icmp slt i32 %48, 100
  br i1 %49, label %50, label %61

50:                                               ; preds = %47
  %51 = load i32, ptr %7, align 4
  %52 = srem i32 %51, 100
  store i32 %52, ptr %7, align 4
  %53 = load i32, ptr %6, align 4
  %54 = load i32, ptr %7, align 4
  %55 = call i32 @dijkstra(i32 noundef %53, i32 noundef %54)
  br label %56

56:                                               ; preds = %50
  %57 = load i32, ptr %6, align 4
  %58 = add nsw i32 %57, 1
  store i32 %58, ptr %6, align 4
  %59 = load i32, ptr %7, align 4
  %60 = add nsw i32 %59, 1
  store i32 %60, ptr %7, align 4
  br label %47, !llvm.loop !13

61:                                               ; preds = %47
  call void @exit(i32 noundef 0) #5
  unreachable
}

declare ptr @"\01_fopen"(ptr noundef, ptr noundef) #1

declare i32 @fscanf(ptr noundef, ptr noundef, ...) #1

attributes #0 = { noinline nounwind optnone ssp uwtable(sync) "frame-pointer"="non-leaf" "no-trapping-math"="true" "probe-stack"="__chkstk_darwin" "stack-protector-buffer-size"="8" "target-cpu"="apple-m1" "target-features"="+aes,+crc,+dotprod,+fp-armv8,+fp16fml,+fullfp16,+lse,+neon,+ras,+rcpc,+rdm,+sha2,+sha3,+v8.1a,+v8.2a,+v8.3a,+v8.4a,+v8.5a,+v8a,+zcm,+zcz" }
attributes #1 = { "frame-pointer"="non-leaf" "no-trapping-math"="true" "probe-stack"="__chkstk_darwin" "stack-protector-buffer-size"="8" "target-cpu"="apple-m1" "target-features"="+aes,+crc,+dotprod,+fp-armv8,+fp16fml,+fullfp16,+lse,+neon,+ras,+rcpc,+rdm,+sha2,+sha3,+v8.1a,+v8.2a,+v8.3a,+v8.4a,+v8.5a,+v8a,+zcm,+zcz" }
attributes #2 = { allocsize(0) "frame-pointer"="non-leaf" "no-trapping-math"="true" "probe-stack"="__chkstk_darwin" "stack-protector-buffer-size"="8" "target-cpu"="apple-m1" "target-features"="+aes,+crc,+dotprod,+fp-armv8,+fp16fml,+fullfp16,+lse,+neon,+ras,+rcpc,+rdm,+sha2,+sha3,+v8.1a,+v8.2a,+v8.3a,+v8.4a,+v8.5a,+v8a,+zcm,+zcz" }
attributes #3 = { noreturn "frame-pointer"="non-leaf" "no-trapping-math"="true" "probe-stack"="__chkstk_darwin" "stack-protector-buffer-size"="8" "target-cpu"="apple-m1" "target-features"="+aes,+crc,+dotprod,+fp-armv8,+fp16fml,+fullfp16,+lse,+neon,+ras,+rcpc,+rdm,+sha2,+sha3,+v8.1a,+v8.2a,+v8.3a,+v8.4a,+v8.5a,+v8a,+zcm,+zcz" }
attributes #4 = { allocsize(0) }
attributes #5 = { noreturn }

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
